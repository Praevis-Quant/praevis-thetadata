use super::{RequestOptions, budgets, check_deadline, deadline_after, framing::RetryAttempt};
use crate::{QueryError, ThetaClient, endpoints::Endpoint};
use praevis_thetadata_arrow::arrow_array::RecordBatch;
use std::time::Duration;
use tokio::time::{Instant, sleep_until};
use tonic::Code;

/// Explicit retry bounds for collecting an eligible, unplanned historical read.
#[derive(Clone, Copy, Debug)]
pub struct RetryPolicy {
    max_attempts: u32,
    timeout: Duration,
    backoff: Duration,
}

impl RetryPolicy {
    /// Attempts include the initial RPC. The timeout covers the whole call,
    /// including admission and backoff. A zero backoff is permitted.
    pub fn new(
        max_attempts: u32,
        timeout: Duration,
        backoff: Duration,
    ) -> Result<Self, QueryError> {
        if max_attempts == 0 || timeout.is_zero() {
            return Err(QueryError::Configuration);
        }
        deadline_after(Some(timeout))?;
        Ok(Self {
            max_attempts,
            timeout,
            backoff,
        })
    }

    /// The historical RPCs currently eligible for this policy.
    pub fn supports(rpc: &str) -> bool {
        matches!(rpc, "GetOptionHistoryQuote" | "GetStockHistoryEod")
    }
}

impl ThetaClient {
    /// Collect one historical read with bounded, explicit replay. The count is
    /// the number of requests submitted to the gRPC transport, including the
    /// first. An error before submitting any request can have a count of zero.
    /// Only a wire CANCELLED status received before response data is eligible.
    pub async fn collect_with_retry<E: Endpoint>(
        &self,
        request: &E,
        options: RequestOptions,
        policy: RetryPolicy,
    ) -> (Result<Vec<RecordBatch>, QueryError>, u32) {
        if !RetryPolicy::supports(E::RPC) {
            return (Err(QueryError::Configuration), 0);
        }
        if let Err(error) = budgets(&self.config).and_then(|()| options.validate()) {
            return (Err(error), 0);
        }
        let timeout = options
            .timeout
            .or(self.config.request_timeout)
            .map_or(policy.timeout, |timeout| timeout.min(policy.timeout));
        let Ok(deadline) = deadline_after(Some(timeout)) else {
            return (Err(QueryError::Configuration), 0);
        };
        let mut attempts = 0;
        loop {
            if let Err(error) = check_deadline(deadline) {
                return (Err(error), attempts);
            }
            let attempt = RetryAttempt::default();
            let result = match self
                .query_attempt(
                    request,
                    options.clone(),
                    Some(timeout),
                    deadline,
                    Some(attempt.clone()),
                )
                .await
            {
                Ok(stream) => stream.collect().await,
                Err(error) => Err(error),
            };
            attempts += u32::from(attempt.submitted());
            if !matches!(result, Err(QueryError::Remote(Code::Cancelled)))
                || !attempt.cancelled_before_data()
                || attempts >= policy.max_attempts
            {
                return (result, attempts);
            }
            let Some(retry_at) = Instant::now()
                .checked_add(policy.backoff)
                .filter(|t| *t < deadline)
            else {
                return (result, attempts);
            };
            sleep_until(retry_at).await;
        }
    }
}
