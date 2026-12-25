//! Python bindings: a thin pass-through over Arrow (P1 PR 6a, plan D.2).
//!
//! Every query runs in Rust (planning, transport, decoding into Arrow) with
//! the GIL released. Results leave through the Arrow PyCapsule interface
//! (`__arrow_c_stream__`, `__arrow_c_array__`), so pyarrow, Polars and pandas
//! import the buffers without copying and Python creates no object per row.
#![forbid(unsafe_code)]
#[rustfmt::skip]
mod kwargs;

use arrow_array::ffi::to_ffi;
use arrow_array::ffi_stream::FFI_ArrowArrayStream;
use arrow_array::{Array, RecordBatch, RecordBatchIterator, StructArray};
use arrow_schema::{Schema, SchemaRef};
use kwargs::Kwargs;
use praevis_thetadata_arrow::{ColumnarDecoder, Limits, ParquetOptions};
use praevis_thetadata_auth::{AuthClient, AuthConfig, Credentials, Environment};
use praevis_thetadata_client::endpoints::Endpoint;
use praevis_thetadata_client::{
    ClientConfig, JobStream, ParquetOutputError, QueryError, QueryStream, RequestOptions,
    RetryPolicy, ThetaClient, Tier, plan as plan_parts,
};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyStopIteration, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyCapsule, PyDict, PyTuple};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::watch;

create_exception!(
    _native,
    ThetaDataError,
    PyException,
    "A query or output failure."
);
create_exception!(
    _native,
    QueryFailed,
    ThetaDataError,
    "A query failed; args: (kind, detail, grpc_code or None)."
);
create_exception!(
    _native,
    SessionEnded,
    QueryFailed,
    "The session is no longer valid (UNAUTHENTICATED); another login may have ended it. Not retried and no automatic login: share one session with existing_authorized_client."
);
create_exception!(
    _native,
    OutputFailed,
    ThetaDataError,
    "A local output failed; args: (kind, detail)."
);

/// One runtime for the process; Python threads block on it with the GIL released.
fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(std::thread::available_parallelism().map_or(2, |n| n.get().min(4)))
            .thread_name("praevis-thetadata")
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

fn kind(error: QueryError) -> &'static str {
    match error {
        QueryError::Input => "input",
        QueryError::Configuration => "configuration",
        QueryError::Connection => "connection",
        QueryError::Deadline => "deadline",
        QueryError::Idle => "idle",
        QueryError::Cancelled => "cancelled",
        QueryError::NoData => "no_data",
        QueryError::SessionEnded => "session_ended",
        QueryError::Busy => "busy",
        QueryError::Remote(_) => "remote",
        QueryError::Decode => "decode",
        QueryError::Schema => "schema",
        QueryError::Unsupported => "unsupported",
        QueryError::Resource(_) => "resource",
        // `QueryError` is non-exhaustive: a newer client error kind.
        _ => "other",
    }
}
/// `QueryFailed(kind, detail, grpc_code)`: the gRPC code name (for example
/// `"Unauthenticated"`) for remote statuses, otherwise `None`.
fn query_error(error: QueryError) -> PyErr {
    query_error_with_attempts(error, None)
}

fn query_error_with_attempts(error: QueryError, attempts: Option<u32>) -> PyErr {
    let code = match error {
        QueryError::Remote(code) => Some(format!("{code:?}")),
        QueryError::SessionEnded => Some("Unauthenticated".to_owned()),
        QueryError::Busy => Some("ResourceExhausted".to_owned()),
        _ => None,
    };
    let args = (kind(error), error.to_string(), code);
    let exception = match error {
        QueryError::SessionEnded => SessionEnded::new_err(args),
        _ => QueryFailed::new_err(args),
    };
    Python::attach(|py| {
        let value = exception.value(py);
        // Keep the original exception even if an instance attribute cannot
        // be attached, for example if allocation fails.
        let _ = value.setattr("scope", error.scope());
        if let Some(attempts) = attempts {
            let _ = value.setattr("attempts", attempts);
        }
    });
    exception
}
fn output_error(error: ParquetOutputError) -> PyErr {
    match error {
        ParquetOutputError::Query(error) => query_error(error),
        ParquetOutputError::Sink(error) => OutputFailed::new_err(("output", error.to_string())),
        // `ParquetOutputError` is non-exhaustive.
        error => OutputFailed::new_err(("output", error.to_string())),
    }
}

/// Per-call options from Python keywords: seconds as floats, all optional.
/// No timeout applies unless one is given here or on the client.
fn request_options(
    timeout: Option<f64>,
    idle_timeout: Option<f64>,
    concurrency: Option<usize>,
) -> PyResult<RequestOptions> {
    // try_from_secs_f64, as the constructor does: from_secs_f64 panics on a
    // value too large for a Duration (1e20), and a panic is a PanicException,
    // which `except Exception` does not catch (0.1.5 review F11). A value that
    // rounds to zero nanoseconds is refused too.
    let seconds = |name: &str, value: Option<f64>| -> PyResult<Option<Duration>> {
        value
            .map(|v| {
                Duration::try_from_secs_f64(v)
                    .ok()
                    .filter(|d| !d.is_zero())
                    .ok_or_else(|| {
                        PyValueError::new_err(format!(
                            "{name}: expected a positive number of seconds"
                        ))
                    })
            })
            .transpose()
    };
    if concurrency.is_some_and(|c| !(1..=64).contains(&c)) {
        return Err(PyValueError::new_err("concurrency: expected 1 to 64"));
    }
    Ok(RequestOptions::default()
        .with_timeout(seconds("timeout", timeout)?)
        .with_idle_timeout(seconds("idle_timeout", idle_timeout)?)
        .with_concurrency(concurrency))
}

/// Runs one typed request; implemented for each way of consuming a result.
pub(crate) trait Runner {
    type Output;
    fn run<E>(self, request: E) -> PyResult<Self::Output>
    where
        E: Endpoint + Clone + Send + Sync + 'static;
}

/// A [`Runner`] as the client's generated dispatch takes it.
struct Run<R>(R);
impl<R: Runner> praevis_thetadata_client::dispatch::Runner for Run<R> {
    type Output = PyResult<R::Output>;
    fn run<E>(self, request: E) -> PyResult<R::Output>
    where
        E: Endpoint + Clone + Send + Sync + 'static,
    {
        self.0.run(request)
    }
}

/// Build the request named `endpoint` from keyword arguments, through the
/// client's generated dispatch (the one generator for Rust and Python), and
/// run it. Errors keep the bindings' Python types and messages.
fn dispatch<R: Runner>(endpoint: &str, kwargs: Kwargs<'_, '_>, runner: R) -> PyResult<R::Output> {
    use praevis_thetadata_client::dispatch::DispatchError;
    match praevis_thetadata_client::dispatch::dispatch(endpoint, kwargs, Run(runner)) {
        Ok(output) => output,
        Err(DispatchError::UnknownEndpoint(name)) => {
            Err(PyValueError::new_err(format!("unknown endpoint: {name}")))
        }
        Err(DispatchError::Source(error)) => Err(error),
        Err(DispatchError::Param(error)) => Err(PyTypeError::new_err(error.to_string())),
        Err(error) => Err(PyValueError::new_err(error.to_string())),
    }
}

/// Share the transport across handles, with a separate cancellation signal for each handle.
async fn until_closed<T>(
    mut closed: watch::Receiver<bool>,
    operation: impl std::future::Future<Output = T>,
) -> Result<T, QueryError> {
    tokio::select! {
        biased;
        _ = closed.wait_for(|closed| *closed) => Err(QueryError::Cancelled),
        result = operation => Ok(result),
    }
}

struct Collect<'a, 'py> {
    py: Python<'py>,
    client: ThetaClient,
    closed: &'a watch::Sender<bool>,
    plan: bool,
    options: RequestOptions,
    retry_policy: Option<RetryPolicy>,
}
impl Runner for Collect<'_, '_> {
    type Output = Table;
    fn run<E>(self, request: E) -> PyResult<Table>
    where
        E: Endpoint + Clone + Send + Sync + 'static,
    {
        let client = self.client;
        let closed = self.closed.subscribe();
        let plan = self.plan;
        let options = self.options;
        if let Some(policy) = self.retry_policy {
            if plan || !RetryPolicy::supports(E::RPC) {
                return Err(PyValueError::new_err(
                    "retry_policy requires plan=False and option_history_quote or stock_history_eod",
                ));
            }
            let (batches, attempts) = self
                .py
                .detach(move || {
                    runtime().block_on(until_closed(
                        closed,
                        client.collect_with_retry(&request, options, policy),
                    ))
                })
                .map_err(query_error)?;
            let batches =
                batches.map_err(|error| query_error_with_attempts(error, Some(attempts)))?;
            let mut table = Table::new(batches);
            table.attempts = Some(attempts);
            return Ok(table);
        }
        let batches = self
            .py
            .detach(move || {
                runtime().block_on(until_closed(closed, async move {
                    if plan {
                        client.job_with(&request, options).await?.collect().await
                    } else {
                        client.query_with(&request, options).await?.collect().await
                    }
                }))
            })
            .map_err(query_error)?
            .map_err(query_error)?;
        Ok(Table::new(batches))
    }
}

enum Source {
    Query(Box<QueryStream>),
    Job(Box<JobStream>),
}
struct Stream<'a, 'py> {
    py: Python<'py>,
    client: ThetaClient,
    closed: &'a watch::Sender<bool>,
    plan: bool,
    options: RequestOptions,
}
impl Runner for Stream<'_, '_> {
    type Output = BatchIterator;
    fn run<E>(self, request: E) -> PyResult<BatchIterator>
    where
        E: Endpoint + Clone + Send + Sync + 'static,
    {
        let client = self.client;
        let closed = self.closed.subscribe();
        let plan = self.plan;
        let options = self.options;
        let source = self
            .py
            .detach(move || {
                runtime().block_on(until_closed(closed, async move {
                    Ok::<_, QueryError>(if plan {
                        Source::Job(Box::new(client.job_with(&request, options).await?))
                    } else {
                        Source::Query(Box::new(client.query_with(&request, options).await?))
                    })
                }))
            })
            .map_err(query_error)?
            .map_err(query_error)?;
        let source = Arc::new(Mutex::new(Some(source)));
        let idle_source = Arc::downgrade(&source);
        let mut closed = self.closed.subscribe();
        let cleanup = runtime().spawn(async move {
            if closed.wait_for(|closed| *closed).await.is_ok()
                && let Some(source) = idle_source.upgrade()
                && let Ok(mut source) = source.lock()
            {
                *source = None;
            }
        });
        Ok(BatchIterator {
            source,
            closed: self.closed.clone(),
            cleanup,
        })
    }
}

struct Parquet<'a, 'py> {
    py: Python<'py>,
    client: ThetaClient,
    closed: &'a watch::Sender<bool>,
    plan: bool,
    path: String,
    options: ParquetOptions,
    request: RequestOptions,
}
impl Runner for Parquet<'_, '_> {
    type Output = (usize, usize, u64);
    fn run<E>(self, request: E) -> PyResult<(usize, usize, u64)>
    where
        E: Endpoint + Clone + Send + Sync + 'static,
    {
        let Self {
            py,
            client,
            closed,
            plan,
            path,
            options,
            request: request_options,
        } = self;
        let mut closed = closed.subscribe();
        let summary = py
            .detach(move || {
                runtime().block_on(async move {
                    let opening = closed.clone();
                    let cancel = async {
                        let _ = closed.wait_for(|closed| *closed).await;
                    };
                    if plan {
                        let job = until_closed(opening, client.job_with(&request, request_options))
                            .await??;
                        job.to_parquet_until(&path, options, cancel).await
                    } else {
                        let stream =
                            until_closed(opening, client.query_with(&request, request_options))
                                .await??;
                        stream.to_parquet_until(&path, options, cancel).await
                    }
                })
            })
            .map_err(output_error)?;
        Ok((summary.rows, summary.row_groups, summary.bytes))
    }
}

/// The wire query and the number of planned parts, for tests and inspection.
struct Describe {
    plan: bool,
}
impl Runner for Describe {
    type Output = (String, usize);
    fn run<E>(self, request: E) -> PyResult<(String, usize)>
    where
        E: Endpoint + Clone + Send + Sync + 'static,
    {
        let parts = if self.plan {
            plan_parts(&request).len()
        } else {
            1
        };
        Ok((format!("{:?}", request.to_query()), parts))
    }
}

/// A client for the direct gRPC service, from exactly one credential source.
/// The Python package's `Client` chooses it in the ADR-0020 order.
#[pyclass(module = "praevis_thetadata._native", frozen)]
struct Client {
    inner: Mutex<Option<ThetaClient>>,
    tier: Tier,
    closed: watch::Sender<bool>,
}

impl Client {
    fn handle(inner: ThetaClient) -> Self {
        Self {
            tier: inner.tier(),
            inner: Mutex::new(Some(inner)),
            closed: watch::channel(false).0,
        }
    }

    fn open_client(&self) -> PyResult<ThetaClient> {
        self.inner
            .lock()
            .map_err(|_| query_error(QueryError::Configuration))?
            .clone()
            .ok_or_else(|| query_error(QueryError::Cancelled))
    }
}

#[pymethods]
impl Client {
    #[new]
    #[pyo3(signature = (*, api_key = None, email = None, password = None, creds_file = None, environment = "prod", request_timeout = None, idle_timeout = None, _auth_url = None, _endpoint = None))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        api_key: Option<String>,
        email: Option<String>,
        password: Option<String>,
        creds_file: Option<std::path::PathBuf>,
        environment: &str,
        request_timeout: Option<f64>,
        idle_timeout: Option<f64>,
        _auth_url: Option<String>,
        _endpoint: Option<String>,
    ) -> PyResult<Self> {
        // Exactly one source, already chosen by the Python layer in the
        // ADR-0020 order. The file is parsed like the CLI parses it.
        let credentials = match (creds_file, api_key, email, password) {
            (Some(path), None, None, None) => Credentials::from_file(&path).map_err(|_| {
                QueryFailed::new_err(("credentials", "could not read the credentials file"))
            })?,
            (None, Some(key), None, None) => Credentials::api_key(key.trim()),
            (None, None, Some(email), Some(password)) => {
                Credentials::email_password(email, password)
            }
            _ => {
                return Err(PyValueError::new_err(
                    "give exactly one of api_key, email and password, or creds_file",
                ));
            }
        };
        let environment = match environment {
            "prod" => Environment::Prod,
            "stage" => Environment::Stage,
            _ => return Err(PyValueError::new_err("environment: 'prod' or 'stage'")),
        };
        // None (the default, as in the vendor package): no limit.
        let seconds = |name: &str, value: Option<f64>| -> PyResult<Option<Duration>> {
            value
                .map(|v| {
                    Duration::try_from_secs_f64(v)
                        .ok()
                        .filter(|d| !d.is_zero())
                        .ok_or_else(|| PyValueError::new_err(format!("{name}: positive seconds")))
                })
                .transpose()
        };
        let mut config = ClientConfig::default()
            .with_request_timeout(seconds("request_timeout", request_timeout)?)
            .with_idle_timeout(seconds("idle_timeout", idle_timeout)?);
        let mut auth_config = AuthConfig::default().with_environment(environment);
        // Test seam, not public API: a loopback fake service for the runnable
        // examples and tests. Plain HTTP is allowed only for 127.0.0.1 or
        // localhost, and only with both URLs given.
        match (_auth_url, _endpoint) {
            (None, None) => {}
            (Some(auth_url), Some(endpoint)) if loopback(&auth_url) && loopback(&endpoint) => {
                auth_config = auth_config
                    .with_auth_url(auth_url)
                    .with_allow_insecure(true);
                config = config
                    .with_endpoint(Some(endpoint))
                    .with_allow_insecure(true);
            }
            _ => {
                return Err(PyValueError::new_err(
                    "_auth_url and _endpoint: both, as http://127.0.0.1 or http://localhost URLs",
                ));
            }
        }

        let inner = py.detach(move || {
            runtime().block_on(async move {
                let auth = AuthClient::new(auth_config)
                    .map_err(|_| query_error(QueryError::Configuration))?;
                // The key is never logged or echoed in errors.
                let session = auth.authenticate(&credentials).await.map_err(|_| {
                    QueryFailed::new_err(("authentication", "authentication failed"))
                })?;
                ThetaClient::with_session(config, session)
                    .await
                    .map_err(|_| query_error(QueryError::Connection))
            })
        })?;
        Ok(Self::handle(inner))
    }

    fn _share(&self, timeout: Option<f64>) -> PyResult<Self> {
        request_options(timeout, None, None)?;
        Ok(Self::handle(self.open_client()?))
    }

    fn close(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            self.closed.send_replace(true);
            drop(inner.take());
        }
    }

    /// The account's tier from the login response: `"FREE"`, `"VALUE"`,
    /// `"STANDARD"` or `"PRO"` (the highest of its subscriptions).
    #[getter]
    fn tier(&self) -> &'static str {
        self.tier.name()
    }

    /// The tier's documented concurrent-request limit (FREE 1, VALUE 2,
    /// STANDARD 4, PRO 8): the default `concurrency` of a planned call. The
    /// client does not coordinate calls with each other.
    #[getter]
    fn default_concurrency(&self) -> usize {
        self.tier.concurrency()
    }

    /// Run `endpoint` (a vendor name such as `stock_history_eod`, or an RPC
    /// name) and return the whole result. With `plan`, long ranges are split
    /// by date and merged in order.
    #[pyo3(signature = (endpoint, *, plan = true, timeout = None, idle_timeout = None, concurrency = None, retry_policy = None, **kwargs))]
    #[allow(clippy::too_many_arguments)]
    fn query(
        &self,
        py: Python<'_>,
        endpoint: &str,
        plan: bool,
        timeout: Option<f64>,
        idle_timeout: Option<f64>,
        concurrency: Option<usize>,
        retry_policy: Option<PyRef<'_, PyRetryPolicy>>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Table> {
        let runner = Collect {
            py,
            client: self.open_client()?,
            closed: &self.closed,
            plan,
            options: request_options(timeout, idle_timeout, concurrency)?,
            retry_policy: retry_policy.map(|policy| policy.0),
        };
        dispatch(endpoint, Kwargs::new(kwargs), runner)
    }

    /// Like `query`, but returns an iterator of batches as they arrive.
    #[pyo3(signature = (endpoint, *, plan = true, timeout = None, idle_timeout = None, concurrency = None, **kwargs))]
    #[allow(clippy::too_many_arguments)]
    fn batches(
        &self,
        py: Python<'_>,
        endpoint: &str,
        plan: bool,
        timeout: Option<f64>,
        idle_timeout: Option<f64>,
        concurrency: Option<usize>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<BatchIterator> {
        let runner = Stream {
            py,
            client: self.open_client()?,
            closed: &self.closed,
            plan,
            options: request_options(timeout, idle_timeout, concurrency)?,
        };
        dispatch(endpoint, Kwargs::new(kwargs), runner)
    }

    /// Write the result to a Parquet file from Rust. Returns
    /// `(rows, row_groups, bytes)`; the file appears only when complete.
    /// Decimal columns get no min/max statistics unless `decimal_statistics`
    /// (memory that grows with the file otherwise; see `ParquetOptions`).
    #[pyo3(signature = (endpoint, path, *, overwrite = false, zstd_level = Some(1), plan = true, decimal_statistics = false, timeout = None, idle_timeout = None, concurrency = None, **kwargs))]
    #[allow(clippy::too_many_arguments)]
    fn to_parquet(
        &self,
        py: Python<'_>,
        endpoint: &str,
        path: String,
        overwrite: bool,
        zstd_level: Option<i32>,
        plan: bool,
        decimal_statistics: bool,
        timeout: Option<f64>,
        idle_timeout: Option<f64>,
        concurrency: Option<usize>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<(usize, usize, u64)> {
        let runner = Parquet {
            py,
            client: self.open_client()?,
            closed: &self.closed,
            plan,
            path,
            options: ParquetOptions::default()
                .with_zstd_level(zstd_level)
                .with_overwrite(overwrite)
                .with_decimal_statistics(decimal_statistics),
            request: request_options(timeout, idle_timeout, concurrency)?,
        };
        dispatch(endpoint, Kwargs::new(kwargs), runner)
    }
}

/// The wire query `endpoint` would send, and how many parts a job plans.
#[pyfunction]
#[pyo3(signature = (endpoint, *, plan = true, **kwargs))]
fn describe(
    endpoint: &str,
    plan: bool,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<(String, usize)> {
    dispatch(endpoint, Kwargs::new(kwargs), Describe { plan })
}

/// Every endpoint as `(vendor_name or "", rpc_name)`.
#[pyfunction]
fn endpoints() -> Vec<(&'static str, &'static str)> {
    // The published Python form: "" for a descriptor-only RPC's wrapper.
    praevis_thetadata_client::dispatch::ENDPOINTS
        .iter()
        .map(|e| (e.wrapper.unwrap_or(""), e.rpc))
        .collect()
}

/// Explicit bounds for retrying a pre-data gRPC cancellation on a historical read.
#[pyclass(name = "RetryPolicy", module = "praevis_thetadata._native", frozen)]
struct PyRetryPolicy(RetryPolicy);

#[pymethods]
impl PyRetryPolicy {
    #[new]
    #[pyo3(signature = (*, max_attempts, timeout, backoff = 0.1))]
    fn new(max_attempts: u32, timeout: f64, backoff: f64) -> PyResult<Self> {
        let timeout = Duration::try_from_secs_f64(timeout)
            .map_err(|_| PyValueError::new_err("timeout: expected finite positive seconds"))?;
        let backoff = Duration::try_from_secs_f64(backoff)
            .map_err(|_| PyValueError::new_err("backoff: expected finite non-negative seconds"))?;
        RetryPolicy::new(max_attempts, timeout, backoff)
            .map(Self)
            .map_err(|_| {
                PyValueError::new_err(
                    "expected a positive attempt count and a finite positive timeout",
                )
            })
    }
}

/// A whole result: Arrow record batches with one schema. Implements the
/// Arrow PyCapsule stream interface, so `pyarrow.table(t)`,
/// `polars.DataFrame(t)` and friends import it without copying.
#[pyclass(module = "praevis_thetadata._native", frozen)]
struct Table {
    batches: Vec<RecordBatch>,
    schema: SchemaRef,
    attempts: Option<u32>,
}
impl Table {
    fn new(batches: Vec<RecordBatch>) -> Self {
        let schema = batches
            .first()
            .map_or_else(|| Arc::new(Schema::empty()), RecordBatch::schema);
        Self {
            batches,
            schema,
            attempts: None,
        }
    }
}

fn stream_capsule<'py>(
    py: Python<'py>,
    batches: Vec<RecordBatch>,
    schema: SchemaRef,
) -> PyResult<Bound<'py, PyCapsule>> {
    let reader = RecordBatchIterator::new(batches.into_iter().map(Ok), schema);
    let stream = FFI_ArrowArrayStream::new(Box::new(reader));
    // Dropping a stream the consumer did not move out releases it.
    PyCapsule::new_with_value(py, stream, c"arrow_array_stream")
}

#[pymethods]
impl Table {
    #[getter]
    fn attempts(&self) -> Option<u32> {
        self.attempts
    }
    #[getter]
    fn num_rows(&self) -> usize {
        self.batches.iter().map(RecordBatch::num_rows).sum()
    }
    #[getter]
    fn column_names(&self) -> Vec<String> {
        self.schema
            .fields()
            .iter()
            .map(|f| f.name().clone())
            .collect()
    }
    fn __len__(&self) -> usize {
        self.num_rows()
    }
    #[pyo3(signature = (requested_schema = None))]
    fn __arrow_c_stream__<'py>(
        &self,
        py: Python<'py>,
        requested_schema: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyCapsule>> {
        // A requested schema is a hint; the exact types are kept.
        let _ = requested_schema;
        stream_capsule(py, self.batches.clone(), self.schema.clone())
    }
    /// The batches, each implementing the Arrow PyCapsule array interface.
    fn batches(&self) -> Vec<Batch> {
        self.batches
            .iter()
            .cloned()
            .map(|batch| Batch { batch })
            .collect()
    }
}

/// One record batch (Arrow PyCapsule array interface).
#[pyclass(module = "praevis_thetadata._native", frozen)]
struct Batch {
    batch: RecordBatch,
}

#[pymethods]
impl Batch {
    #[getter]
    fn num_rows(&self) -> usize {
        self.batch.num_rows()
    }
    #[getter]
    fn column_names(&self) -> Vec<String> {
        self.batch
            .schema()
            .fields()
            .iter()
            .map(|f| f.name().clone())
            .collect()
    }
    fn __len__(&self) -> usize {
        self.batch.num_rows()
    }
    #[pyo3(signature = (requested_schema = None))]
    fn __arrow_c_array__<'py>(
        &self,
        py: Python<'py>,
        requested_schema: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let _ = requested_schema;
        let data = StructArray::from(self.batch.clone()).into_data();
        let (array, schema) =
            to_ffi(&data).map_err(|e| PyValueError::new_err(format!("Arrow export: {e}")))?;
        let schema = PyCapsule::new_with_value(py, schema, c"arrow_schema")?;
        let array = PyCapsule::new_with_value(py, array, c"arrow_array")?;
        PyTuple::new(py, [schema.into_any(), array.into_any()])
    }
    fn __arrow_c_stream__<'py>(
        &self,
        py: Python<'py>,
        requested_schema: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyCapsule>> {
        let _ = requested_schema;
        stream_capsule(py, vec![self.batch.clone()], self.batch.schema())
    }
}

/// Batches in order as they arrive; each step releases the GIL while it
/// waits. A column with no value yet is `Null` in early batches.
#[pyclass(module = "praevis_thetadata._native", frozen)]
struct BatchIterator {
    source: Arc<Mutex<Option<Source>>>,
    closed: watch::Sender<bool>,
    cleanup: tokio::task::JoinHandle<()>,
}

impl Drop for BatchIterator {
    fn drop(&mut self) {
        self.cleanup.abort();
    }
}

#[pymethods]
impl BatchIterator {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }
    fn __next__(&self, py: Python<'_>) -> PyResult<Batch> {
        if *self.closed.borrow() {
            return Err(query_error(QueryError::Cancelled));
        }
        let taken = self
            .source
            .lock()
            .map_err(|_| PyValueError::new_err("iterator poisoned"))?
            .take();
        let Some(mut source) = taken else {
            return Err(PyStopIteration::new_err(()));
        };
        let closed = self.closed.subscribe();
        let (source, next) = py
            .detach(move || {
                runtime().block_on(until_closed(closed, async move {
                    let next = match &mut source {
                        Source::Query(stream) => stream.next_batch().await,
                        Source::Job(job) => job.next_batch().await,
                    };
                    (source, next)
                }))
            })
            .map_err(query_error)?;
        match next {
            Ok(Some(batch)) => {
                let mut slot = self
                    .source
                    .lock()
                    .map_err(|_| PyValueError::new_err("iterator poisoned"))?;
                if *self.closed.borrow() {
                    return Err(query_error(QueryError::Cancelled));
                }
                *slot = Some(source);
                Ok(Batch { batch })
            }
            Ok(None) => Err(PyStopIteration::new_err(())),
            Err(error) => Err(query_error(error)),
        }
    }
    /// Stop the query and release its requests.
    fn cancel(&self) {
        if let Ok(mut source) = self.source.lock() {
            *source = None;
        }
    }
}

/// A plain-HTTP URL on this machine: `http://127.0.0.1[:port]/…` or
/// `http://localhost[:port]/…`.
fn loopback(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // No userinfo: in `http://localhost:1@example.com/` the host is example.com.
    if authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or_default();
    host == "127.0.0.1" || host == "localhost"
}

/// Test seam for `request_options`: the per-call options Python keywords
/// make, as `(timeout_s, idle_timeout_s, concurrency)`, without logging in.
#[pyfunction]
#[pyo3(signature = (timeout = None, idle_timeout = None, concurrency = None))]
fn _request_options(
    timeout: Option<f64>,
    idle_timeout: Option<f64>,
    concurrency: Option<usize>,
) -> PyResult<(Option<f64>, Option<f64>, Option<usize>)> {
    let options = request_options(timeout, idle_timeout, concurrency)?;
    Ok((
        options.timeout.map(|d| d.as_secs_f64()),
        options.idle_timeout.map(|d| d.as_secs_f64()),
        options.concurrency,
    ))
}

/// Decode encoded `ResponseData` messages (one request's responses, as the
/// vendor baseline captures them) into a whole result, with the GIL released.
/// The offline counterpart of the vendor package's `_convert_response_stream`,
/// for conversion-only comparisons; no network.
#[pyfunction]
fn _decode_frames(py: Python<'_>, frames: Vec<Vec<u8>>) -> PyResult<Table> {
    let batches = py
        .detach(move || {
            let mut decoder = ColumnarDecoder::new(Limits::default())?;
            let mut out = Vec::new();
            for frame in &frames {
                decoder.push_encoded(frame)?;
                if decoder.buffered_rows() >= 65_536 {
                    out.extend(decoder.flush());
                }
            }
            out.extend(decoder.flush());
            Ok::<_, praevis_thetadata_arrow::DecodeError>(praevis_thetadata_client::unify(out))
        })
        .map_err(|e| PyValueError::new_err(format!("decode: {e:?}")))?;
    Ok(Table::new(batches))
}

/// Encoded synthetic `ResponseData` messages, one row each as the vendor
/// sends them (2 timestamps, 6 prices, `columns - 8` integers), for offline
/// tests of the capture tooling.
#[pyfunction]
#[pyo3(signature = (rows, *, columns = 16))]
fn _synthetic_frames(
    py: Python<'_>,
    rows: usize,
    columns: usize,
) -> PyResult<Vec<Py<pyo3::types::PyBytes>>> {
    use praevis_thetadata_proto::endpoints::{
        CompressionDescription, DataTable, DataValue, DataValueList, Price, ResponseData,
        ZonedDateTime, data_value::DataType,
    };
    use prost::Message;
    if columns < 8 {
        return Err(PyValueError::new_err("columns >= 8"));
    }
    let headers: Vec<String> = (0..columns).map(|c| format!("c{c}")).collect();
    let frames: Vec<Vec<u8>> = (0..rows as i64)
        .map(|r| {
            let mut values = vec![
                Some(DataType::Timestamp(ZonedDateTime {
                    epoch_ms: 1_718_380_800_000 + r as u64,
                    zone: 0,
                    ..Default::default()
                })),
                Some(DataType::Timestamp(ZonedDateTime {
                    epoch_ms: 1_718_402_400_000 + r as u64,
                    zone: 0,
                    ..Default::default()
                })),
            ];
            values.extend((0..6).map(|k| {
                Some(DataType::Price(Price {
                    value: 18_900 + (r % 97) as i32 + k,
                    r#type: 8,
                }))
            }));
            values.extend((8..columns).map(|k| Some(DataType::Number(r * 7 + k as i64))));
            let table = DataTable {
                headers: headers.clone(),
                data_table: vec![DataValueList {
                    values: values
                        .into_iter()
                        .map(|data_type| DataValue { data_type })
                        .collect(),
                }],
            };
            let bytes = table.encode_to_vec();
            ResponseData {
                original_size: bytes.len() as i32,
                compressed_data: zstd::bulk::compress(&bytes, 3).expect("zstd"),
                compression_description: Some(CompressionDescription { algo: 1, level: 3 }),
                flat_file_manifest: None,
            }
            .encode_to_vec()
        })
        .collect();
    Ok(frames
        .iter()
        .map(|f| pyo3::types::PyBytes::new(py, f).unbind())
        .collect())
}

/// Synthetic vendor-shaped rows through the real decoder, for tests and the
/// D.2 gates: `rows` rows of 2 timestamps, 6 prices and `columns - 8`
/// integers, `per_message` rows per message.
#[pyfunction]
#[pyo3(signature = (rows, *, columns = 16, per_message = 4096))]
fn _synthetic(py: Python<'_>, rows: usize, columns: usize, per_message: usize) -> PyResult<Table> {
    use praevis_thetadata_proto::endpoints::{
        CompressionDescription, DataTable, DataValue, DataValueList, Price, ResponseData,
        ZonedDateTime, data_value::DataType,
    };
    use prost::Message;
    if columns < 8 || per_message == 0 {
        return Err(PyValueError::new_err("columns >= 8 and per_message > 0"));
    }
    let batches = py.detach(move || {
        let headers: Vec<String> = (0..columns).map(|c| format!("c{c}")).collect();
        let mut decoder = ColumnarDecoder::new(Limits::default()).expect("default limits");
        let mut out = Vec::new();
        let mut start = 0;
        while start < rows {
            let end = (start + per_message).min(rows);
            let table = DataTable {
                headers: headers.clone(),
                data_table: (start..end)
                    .map(|r| {
                        let r = r as i64;
                        let mut values: Vec<Option<DataType>> = vec![
                            Some(DataType::Timestamp(ZonedDateTime {
                                epoch_ms: 1_718_380_800_000 + r as u64,
                                zone: 0,
                                ..Default::default()
                            })),
                            Some(DataType::Timestamp(ZonedDateTime {
                                epoch_ms: 1_718_402_400_000 + r as u64,
                                zone: 0,
                                ..Default::default()
                            })),
                        ];
                        values.extend((0..6).map(|k| {
                            Some(DataType::Price(Price {
                                value: 18_900 + (r % 97) as i32 + k,
                                r#type: 8,
                            }))
                        }));
                        values
                            .extend((8..columns).map(|k| Some(DataType::Number(r * 7 + k as i64))));
                        DataValueList {
                            values: values
                                .into_iter()
                                .map(|data_type| DataValue { data_type })
                                .collect(),
                        }
                    })
                    .collect(),
            };
            let bytes = table.encode_to_vec();
            decoder
                .push(&ResponseData {
                    original_size: bytes.len() as i32,
                    compressed_data: zstd::bulk::compress(&bytes, 1).expect("zstd"),
                    compression_description: Some(CompressionDescription { algo: 1, level: 1 }),
                    flat_file_manifest: None,
                })
                .expect("synthetic rows decode");
            if decoder.buffered_rows() >= 65_536 {
                out.extend(decoder.flush());
            }
            start = end;
        }
        out.extend(decoder.flush());
        out
    });
    Ok(Table::new(batches))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("ThetaDataError", m.py().get_type::<ThetaDataError>())?;
    m.add("QueryFailed", m.py().get_type::<QueryFailed>())?;
    m.add("OutputFailed", m.py().get_type::<OutputFailed>())?;
    m.add("SessionEnded", m.py().get_type::<SessionEnded>())?;
    m.add_class::<Client>()?;
    m.add_class::<PyRetryPolicy>()?;
    m.add_class::<Table>()?;
    m.add_class::<Batch>()?;
    m.add_class::<BatchIterator>()?;
    m.add_function(wrap_pyfunction!(describe, m)?)?;
    m.add_function(wrap_pyfunction!(endpoints, m)?)?;
    m.add_function(wrap_pyfunction!(_synthetic, m)?)?;
    m.add_function(wrap_pyfunction!(_decode_frames, m)?)?;
    m.add_function(wrap_pyfunction!(_request_options, m)?)?;
    m.add_function(wrap_pyfunction!(_synthetic_frames, m)?)?;
    Ok(())
}
