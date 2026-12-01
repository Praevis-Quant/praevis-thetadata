# Vendor behaviours

These observations concern ThetaData's historical gRPC service. A dated
observation describes the tested request and client version. It does not
establish a rule for every symbol, date, interval, or server. The error
classification and opt-in retry below are proposals for review.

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
ThetaData endpoint or credentials. The implementation proposals below
do not depend on running a live comparison.

## Divergence table

Defaults below describe the affected behaviour. The proposal keeps
existing Praevis defaults and exception types. Existing contract
differences remain visible in the [compatibility table](user-guide.md#compatibility-with-the-vendor-python-package).

| Feature | Vendor default | Our default | Opt-in |
| --- | --- | --- | --- |
| Terminal `CANCELLED`, `INTERNAL`, or `INVALID_ARGUMENT` | Propagates `grpc.RpcError`. One wrapper call, with no application-level replay. | Propagates `QueryFailed` with the remote code. No application-level replay. | Proposed bounded retry for eligible `CANCELLED` only. |
| Error scope | gRPC status via `RpcError.code()`. No scope attribute. | Existing exception type and `(kind, detail, grpc_code)` args. Proposal adds diagnostic `scope`. | None. Classification does not select a retry or initiate login. |
| Expired session | Propagates `UNAUTHENTICATED`. No automatic login. | Raises `SessionEnded`, a `QueryFailed`. No automatic login. | Both provide `existing_authorized_client` for explicit sharing. |
| Aggregate request rejected | Returns the error for the supplied interval. | Surfaces the error without falling back to ticks or a different interval. | Caller explicitly issues a separate tick request. |
| Historical data revisions | Returns the service's current response. | Returns the service's response for that call. | Caller can compare or replace versioned extracts explicitly. |
| Request planning (existing difference) | Sends the request as supplied. | Vendor-named wrappers default to `plan=True` and may split requests. | `plan=False` sends the request as supplied. The retry proposal does not alter planning defaults. |

## Proposal for review

### Error classification

Add a `scope` attribute to query exceptions without changing
their classes, inheritance, `args`, status codes, or messages. Derive it
from the structured status and keep it independent of scheduling decisions.
The initial conservative mapping is:

| Status available on the exception | Proposed scope | Meaning |
| --- | --- | --- |
| `InvalidArgument`, `OutOfRange`, `FailedPrecondition` | `request` | This request or its prerequisites failed. The classification makes no claim about which parameter or service-side condition caused it. |
| `Unauthenticated` | `session` | Authentication failed for this call. The status does not prove a second login caused it. |
| `Unavailable` | `transient` | The operation may succeed later. It is still terminal under the default policy. |
| Other codes or no code, including `Cancelled`, `Internal`, and local cancellation | `unknown` | The status gives insufficient evidence for a retry decision. |

In particular, `SessionEnded` keeps its current shape. A local
cancellation still has its existing kind and no gRPC code. Test the
classification and existing exception contract with synthetic statuses
before and during streaming. [Python error adapter](../crates/praevis-thetadata-py/src/lib.rs)
[Native status mapping](../crates/praevis-thetadata-client/src/framing.rs)

### Explicit retry for an idempotent read

Keep the policy absent by default. For a first implementation, expose it
only on the enhanced collected `query` API with `plan=False`, for explicitly
supported idempotent historical reads. The vendor-named methods, streaming
`batches`, planned jobs and `to_parquet` retain their existing paths. This
keeps the retry unit one RPC and keeps attempt metadata off dataframes.

- Retry only an eligible gRPC `Cancelled` response before any response
  message arrives. Never retry caller cancellation, cancellation of
  ambiguous origin, a terminal status after data has arrived, or
  `Internal`, `InvalidArgument` or `Unauthenticated`. Confirm that the
  transport can distinguish the eligible case before implementing it.
- Require explicit finite attempt and time bounds. Count the first try
  as attempt one. Backoff must respect cancellation and the same overall
  deadline. Retry the same request using the same authorized session.
  There is no login, request rewrite, tick fallback, or default retry.
- Expose the number of RPC attempts on the enhanced result and on failure
  under the opt-in policy. Keep `QueryFailed.args` intact and return the
  final error using its current class and code. A retry repeats a read
  and can consume quota or return a newer vendor revision.
- Use loopback tests that count calls: the default makes one attempt,
  approved pre-data cancellation can retry, and partial data, local
  cancellation, ineligible codes and deadline exhaustion never trigger
  another call. Verify attempt counts on success and terminal failure
  and that two attempts cannot produce duplicate rows.

[ADR-0021](adr/0021-per-call-library.md) records the existing per-call
contract. Review the classification and the optional retry separately
before opening either implementation PR. Confirm eligible endpoints,
transport provenance and attempt-reporting API at that review.
