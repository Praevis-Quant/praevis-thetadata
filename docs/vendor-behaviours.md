# Vendor behaviours

These observations concern ThetaData's historical gRPC service. A dated
observation describes the tested request and client version. It does not
establish a rule for every symbol, date, interval, or server. The error
classification and opt-in retry below describe `praevis-thetadata` 0.1.6.

## Observations

| Date and client | Observation |
| --- | --- |
| Reported 2026-12-01, options-research using `praevis-thetadata` 0.1.5 | Bulk `option_history_quote` with wildcard expiration and strike at a five-minute interval had 28 symbol-days with repeatable `INVALID_ARGUMENT` and 21 with persistent `INTERNAL`. An affected contract was AAPL, 2022-04-01, expiration 2022-05-20, put 165. The five-minute and one-minute requests failed. A tick request for 11:29–11:31 returned 1,155 rows, and the corresponding aggregate request on 2022-03-31 worked. |
| Reported 2026-12-01, options-research using `praevis-thetadata` 0.1.5 | Long pulls encountered `CANCELLED` about every eight minutes and occasional `INTERNAL`. Connection recycling is a possible explanation. The status and timing alone do not identify the source of a cancellation or establish an eight-minute limit. |
| Reported 2026-12-01, options-research using `praevis-thetadata` 0.1.5 | Repeat pulls of historical data showed differences in bids, asks, and volumes. The report gives no exact pull times, cause, or revision schedule. Record the retrieval timestamp and request parameters when retaining historical extracts. |
| Observed 2026-11-05, `praevis-thetadata` 0.1.0-alpha.2 at `8aaa445` | A second login ended the earlier session. The first client then received `UNAUTHENTICATED` and the second succeeded. Share a session with `existing_authorized_client` in Python or clone the Rust client. [Session probe](performance/p1-exit-results.md#finding-one-session-per-account-confirmed-by-opt-session-001) |

For repeatable bar rejections, record the affected contract, day and
interval. An explicit tick query can help establish whether underlying
ticks are available. A successful tick window does not establish that a
whole day is available or that locally aggregated ticks would match vendor
bars. Keep the gap visible in the bulk-pull result. A repeated
`INVALID_ARGUMENT` or `INTERNAL` alone does not establish that a login
expired.

## ThetaData Support, 2026-12-01

The entries below paraphrase ThetaData Support's reply of 2026-12-01.
The service observations describe the behaviour Support reported on that
date. The package and wrapper checks use the `thetadata` 1.0.18 baseline.

- **Transient `no_data`.** Support says a plain `no_data` for a date
  known to have data can be transient under load and can be retried.
  The code alone cannot distinguish a transient reply from a genuine
  coverage gap. When Praevis surfaces a `QueryFailed` with kind
  `no_data`, the caller decides whether to retry. The library's opt-in
  policy covers only eligible gRPC `CANCELLED`.
- **NDX options history.** Support says Nasdaq-100 index options are split
  between `NDX` and `NDXP`, with most contracts under `NDXP`. Support
  reports `no_data` for Greeks EOD on both roots before 2026-05-08 because
  ThetaData's NDX index price history starts on that date. Option History
  EOD has data for earlier years. Query both roots when the contract
  universe requires both.
- **Caller-supplied underlying for snapshots.** Support confirms that
  Greeks snapshots accept `stock_price` for a caller-supplied underlying
  price. Comparing the 1.0.18 signatures with the generated Python
  wrappers and Rust dispatch confirms all nine matching methods expose
  and forward the optional `stock_price`. The matching methods include
  `option_snapshot_greeks_implied_volatility` and the regular and binomial
  variants of `all`, `first_order`, `second_order` and `third_order`. This snapshot parameter does not
  provide a historical Greeks EOD backfill.
  [Vendor signatures](research/python-1.0.18-catalog.md) ·
  [Python wrappers](../crates/praevis-thetadata-py/python/praevis_thetadata/_vendor.py) ·
  [Rust dispatch](../crates/praevis-thetadata-client/src/dispatch/generated.rs)
- **Undeclared Python dependency.** Support confirms that `thetadata`
  1.0.18 imports `dotenv` from `python-dotenv` without declaring
  `python-dotenv` in its package metadata. The vendor baseline already
  records the issue and supplies that dependency explicitly.
  [Baseline requirements](../bench/python-baseline/requirements.in)

## Official Python behaviour

On 2026-12-01, static inspection of the hash-verified `thetadata` 1.0.18
wheel confirmed that `ThetaClient.option_history_quote` sends one
`GetOptionHistoryQuote` call and consumes the response stream before
returning a dataframe. It converts `NOT_FOUND` into `NoDataFoundError`
and re-raises every other `grpc.RpcError`. A terminal `CANCELLED`,
`INTERNAL`, `INVALID_ARGUMENT`, or `UNAUTHENTICATED` reaches the caller
without a dataframe, including when the error arrives during iteration.
The wrapper does not resubmit the request, change the interval, resume a
stream, or reauthenticate. [Wheel provenance and source](research/thetadata-1.0.18.md#inputs-and-method)

The constructor creates a standard gRPC channel without an explicit
retry policy. gRPC can perform transparent retries before a call is
committed. That is separate from replaying an application call after a
terminal status. The source audit establishes the wrapper's behaviour.
It does not establish how the vendor's production infrastructure ends a
connection or what a particular `grpcio` installation observes before
the status reaches the wrapper. [gRPC retry guide](https://grpc.io/docs/guides/retry/)

No vendor code was executed for this review. A controlled loopback check
using the pinned PC baseline can confirm actual status propagation and
count server invocations before and after headers or a response batch.
It would need approval and would use fake authentication and no actual
ThetaData endpoint or credentials. The client-side implementation was
tested against synthetic services.

## Divergence table

Praevis retains its existing defaults and exception types. Other contract
differences are listed in the [compatibility table](user-guide.md#compatibility-with-the-vendor-python-package).

| Feature | Vendor default | Our default | Opt-in |
| --- | --- | --- | --- |
| Terminal `CANCELLED`, `INTERNAL`, or `INVALID_ARGUMENT` | Propagates `grpc.RpcError`. One wrapper call, with no application-level replay. | Propagates `QueryFailed` with the remote code. No application-level replay. | Bounded retry for eligible `CANCELLED` only. |
| Terminal `NOT_FOUND` | For the audited `option_history_quote` wrapper, raises `NoDataFoundError`. | A surfaced no-data query error has kind `no_data`. No replay. | Caller decides whether to retry. |
| Error scope | gRPC status via `RpcError.code()`. No scope attribute. | Existing exception type and `(kind, detail, grpc_code)` args. Adds diagnostic `scope`. | None. Classification does not select a retry or initiate login. |
| Expired session | Propagates `UNAUTHENTICATED`. No automatic login. | Raises `SessionEnded`, a `QueryFailed`. No automatic login. | Both provide `existing_authorized_client` for explicit sharing. |
| Aggregate request rejected | Returns the error for the supplied interval. | Surfaces the error without falling back to ticks or a different interval. | Caller explicitly issues a separate tick request. |
| Historical data revisions | Returns the service's current response. | Returns the service's response for that call. | Caller can compare or replace versioned extracts explicitly. |
| Request planning (existing difference) | Sends the request as supplied. | Vendor-named wrappers default to `plan=True` and may split requests. | `plan=False` sends the request as supplied. The opt-in retry requires `plan=False`. |

## Error classification

Errors raised by the client carry diagnostic `scope` metadata on
`QueryFailed` and its `SessionEnded` subclass. The classes, inheritance, `args` and messages
are preserved.

| Status available on the exception | Scope | Meaning |
| --- | --- | --- |
| `InvalidArgument`, `OutOfRange`, `FailedPrecondition` | `request` | This request or its prerequisites failed. The classification makes no claim about which parameter or service-side condition caused it. |
| `Unauthenticated` | `session` | Authentication failed for this call. The status does not prove a second login caused it. |
| `Unavailable` | `transient` | The operation may succeed later. It is still terminal under the default policy. |
| Other codes or no code, including `Cancelled`, `Internal`, and local cancellation | `unknown` | The status gives insufficient evidence for a retry decision. |

In particular, `SessionEnded` keeps its current shape. A local
cancellation still has its existing kind and no gRPC code. Synthetic tests
cover the classification and existing exception contract. [Python error adapter](../crates/praevis-thetadata-py/src/lib.rs)
[Native status mapping](../crates/praevis-thetadata-client/src/framing.rs)

## Explicit retry for an idempotent read

A policy is optional on the enhanced, collected `query()` with
`plan=False`. It supports `option_history_quote` and `stock_history_eod`.
Vendor-named methods, streaming `batches()`, planned jobs and
`to_parquet()` have no retry policy.

```python
import praevis_thetadata as pt

policy = pt.RetryPolicy(max_attempts=2, timeout=30, backoff=0.1)
try:
    result = client.query(
        "option_history_quote", symbol="AAPL", expiration="*",
        date="2022-03-31", interval="5m", plan=False, retry_policy=policy,
    )
    print(result.attempts)
except pt.QueryFailed as error:
    print(error.scope, error.attempts, error.args[2])
    raise
```

Only an explicit gRPC `CANCELLED` in server headers or trailers, before
any response bytes, can trigger a retry. A local cancellation or transport
failure that only looks like `CANCELLED` remains terminal. Any response
data, even a zero-row message, makes the request ineligible for replay.
`INTERNAL`, `INVALID_ARGUMENT` and `UNAUTHENTICATED` remain terminal.

The attempt bound includes the initial call. All attempts, admission
and backoff share one deadline, limited by the shorter of the policy's
`timeout` and the effective query timeout if set. If the backoff would
extend beyond that deadline, the last error is returned. Backoff defaults
to 0.1 seconds when a policy is supplied. The retry sends the same read
with the same session. A repeated read can consume quota or return a
newer vendor revision.

With a policy, `Result.attempts` and `QueryFailed.attempts` count requests
submitted to the transport, including the first. They can be zero when a
query fails before submission. Without a policy, `Result.attempts` is
`None` and exceptions have no attempt attribute.
[Per-call policy](adr/0021-per-call-library.md)


### Design note for a possible no-data retry

Keep no-data retry caller-owned until there is evidence that a shared
policy would recover enough known-covered requests to justify the extra
calls. The NDX Greeks EOD gap illustrates why `no_data` alone is a poor
retry selector.

If recurring bulk pulls justify an extension, add a separate opt-in for
eligible unplanned, collected historical reads that the caller has
independently established are covered. Match remote `NOT_FOUND` before
any response data. Keep the same session and request, shared deadline,
backoff and attempt count. Allow one extra attempt initially. Measure
recovery, extra requests and tail latency before broadening eligibility.
Reserve any new policy for the enhanced `query()` call with explicit
opt-in.
