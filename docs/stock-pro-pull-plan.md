# One-month ThetaData Stock PRO pull

Prepared 2026-12-03. The Coordinator will run the probes after Joey approves
and Stock PRO is active. The Coordinator reported that the 2026-12-02 weekly
live run completed all 15 steps with exit code 0 and zero drift findings.
The [weekly run](live-runbook.md) does not establish Stock PRO acceptance
for endpoints previously denied on the accounts in the coverage table.

## Endpoints and planning limits

ThetaData advertises tick-level Stock PRO history from 2012-06-01 for UTP
symbols and from 2020-01-01 for CTA-only symbols such as SPY, with up to eight
concurrent requests. These are vendor claims. Check availability on the
requested symbol, date, feed and endpoint before sizing a backfill.
[Subscriptions](https://www.thetadata.net/docs/Articles/Getting-Started/Subscriptions.html) ·
[Making requests](https://www.thetadata.net/docs/Articles/Data-And-Requests/Making-Requests.html)

| Endpoint | What it provides and how to bound it |
| --- | --- |
| `stock_history_eod` | One symbol and an inclusive `start_date`–`end_date` range. ThetaData generates the national EOD report at 17:15 ET. Earlier FREE gRPC tests accepted 365 and 366 calendar days and rejected 731. The exact server maximum remains unmeasured. Praevis uses 366-day chunks when planning is enabled. One request per symbol is enough for a month. [ThetaData EOD](https://www.thetadata.net/docs/operations_python/stock_history_eod.html) · [Observed spans](performance/p0-results.md#5-free-limits-observed-not-guaranteed) |
| `stock_history_ohlc` | SIP-rule trade bars. ThetaData lists `tick`, `10ms`, `100ms`, `500ms`, `1s`, `5s`, `10s`, `15s`, `30s`, `1m`, `5m`, `10m`, `15m`, `30m` and `1h`. The endpoint docs specify single-day requests below `1m`, including the listed `tick` interval, and up to one month for multi-day requests. The exact meaning of one month on gRPC is unverified. General sizing guidance recommends keeping responses below one million ticks and suggests one week at 100 ms or one month at 1 s. Use the stricter endpoint rule for OHLC. Praevis plans OHLC in one-day chunks by default when planning is enabled. Set `venue="utp_cta"` explicitly for merged SIP data and specify the interval since the wrapper defaults are `nqb` (Nasdaq Basic) and `1s`. [ThetaData OHLC](https://www.thetadata.net/docs/operations_python/stock_history_ohlc.html) · [Request sizing](https://thetadata.net/docs/Articles/Data-And-Requests/Request-Sizing.html) |
| `stock_history_trade` | Individual trades for one symbol, with an optional intraday time window. Use `utp_cta` and budget one request per symbol per trading day for a tick pull. Dense days may need smaller time windows to stay under the sizing guidance. [ThetaData trades](https://www.thetadata.net/docs/operations_python/stock_history_trade.html) |
| `stock_flat_file_eod` | Stock PRO, all symbols for one date. ThetaData estimates about 1.5 MB of CSV and about 1 second per day. [ThetaData flat EOD](https://www.thetadata.net/docs/operations_python/stock_flat_file_eod.html) |
| `stock_flat_file_trade_quote` | Stock PRO, all symbols for one date. Each trade is paired with the last NBBO as of the trade. This export omits standalone quote updates. ThetaData estimates about 14 GB of CSV and about 30 minutes per day. [ThetaData flat trade quote](https://www.thetadata.net/docs/operations_python/stock_flat_file_trade_quote.html) · [Flat-file contents](https://thetadata.net/docs/Flat-Files/Getting-Started.html) |
| `stock_list_symbols` | Undated symbol catalog updated overnight. ThetaData describes it as covering traded symbols and does not specify delisted-symbol completeness. Each row contains a symbol, with no listing dates or issuer ID. Use a dated security master or exchange listing history for a historical universe, and check data availability separately. [ThetaData symbols](https://www.thetadata.net/docs/operations_python/stock_list_symbols.html) |
| `calendar_year` | Takes a string such as `"2024"` and lists full closures and early closes. Start from weekdays, remove full closures and use the reported close time on shortened sessions. ThetaData documents holiday coverage from 2012 through the end of next calendar year. Budget one request per distinct calendar year. [ThetaData calendar](https://www.thetadata.net/docs/operations_python/calendar_year.html) |

Both flat files are available for the seven most recent **calendar** days.
The previous day's file is typically ready by 00:30–01:00 ET. A month of
flat files requires rolling collection within that window or a separate
arrangement with ThetaData for older files. At 20 trading days, the vendor's
CSV estimates imply about 30 MB for EOD or 280 GB for trade quote. gRPC
transfer size, on-disk Parquet size and client throughput remain unmeasured.
[Flat-file availability and sizes](https://thetadata.net/docs/Flat-Files/Getting-Started.html)

For a fixed historical month, record the date bounds, symbol list, feed and
session hours before starting. For `N` symbols over `D` trading days, budget
`N` EOD requests, `N` requests for one-minute or coarser bars if the complete
span succeeds, or `N × D` daily requests before any intraday subdivision.
A rolling market-wide flat pull costs `D` requests per selected file type.
Choose the smallest product that satisfies the analysis. Estimate completion
time and disk from the matching workload and leave room for failed or
missing partitions.

## Gaps in current coverage

The [coverage table](endpoints/coverage.md) records successful responses and
decoder checks for stock symbol and date lists and stock EOD. It also records
a successful `calendar_year` check on the Options PRO account, with FREE
unprobed. Those checks leave the delisted-symbol catalog and historical data
pairing, tape-specific tick boundaries, exact spans and Stock PRO throughput
open. The same Options PRO run checked `calendar_open_today` and
`calendar_on_date`. The FREE column leaves the former unprobed and
records a VALUE requirement for the latter.

The table has no successful live stock response or decoder comparison for
OHLC, trade, quote or trade-quote history, any stock snapshot or at-time
endpoint, or either flat file in this plan. The FREE column marks
`stock_snapshot_market_value`, `stock_history_trade_quote`,
`stock_at_time_trade` and `stock_flat_file_trade_quote` unprobed, and the
Options PRO column records a stock-tier denial for each. The separately gated
`stock_flat_file_quote` has no probe on either account. This plan targets
OHLC, trade and the two named flat files. Quote and trade-quote history,
snapshots, at-time and the gated quote flat file remain outside its budget.

## Coordinator probe plan

Run once in a single authenticated session, while no other account job is
running. The full path is **51 data RPCs plus one login**. The path without
the two flat-file probes is **49 data RPCs plus one login**. Use a single-RPC
call path for each case, with Python `plan=False` and the retry policy off,
or the corresponding direct Rust request. Treat all times as New York
exchange time. Run serially except for the specified throughput batches.

Record the date, client version, tier, endpoint, exact parameters, rows,
elapsed time and terminal status (including gRPC code) for each request.
Set a 60-second wall deadline per request after submission, including the
flat-file prefix probes. Limit the entire session to 30 minutes. Stop on
authentication or session loss, throttling or service unavailability, and
record the unsent cases. Stop after the entitlement phase if either
2024 EOD control fails or a tick control receives a tier denial. Do not retry, sign in again, or substitute new
requests. A timeout, an empty result, a tier rejection and a successful
response are distinct outcomes.

| Phase | Data RPCs | Exact workload |
| --- | ---: | --- |
| Calendar and catalog | 2 | `calendar_year(year="2024")` and `stock_list_symbols()` once each. Check that the calendar includes 2024-06-19 as a full closure and retain the early-close entries. Drain the catalog to end of stream to determine membership. If it fails or hits the deadline, mark membership unknown. |
| Entitlement and tape boundaries | 6 | EOD for AAPL and SPY on 2024-06-14 (2). `stock_history_trade` with `venue="utp_cta"` from 10:00:00 to 10:00:10 ET for AAPL on 2012-06-01 and 2019-12-31, and SPY on 2019-12-31 and 2020-01-02 (4). The matching 2019 date gives a UTP control for the pre-cutoff CTA probe. Stop each trade stream at 4,000 rows if it reaches that cap and mark it partial. |
| Delisted-symbol check | 8 | Four symbol/date pairs below. For each, send one EOD request and one `stock_history_ohlc` request with `interval="1m"`, `venue="utp_cta"` and 09:30:00–09:59:00 ET. Reuse the catalog result. |
| EOD span | 4 | AAPL, common end date 2025-12-03. Test starts 2024-12-04, 2024-12-03, 2024-12-02 and 2023-12-04 for inclusive spans of 365, 366, 367 and 731 days. Record acceptance, row count, and first and last returned dates. |
| OHLC span | 5 | AAPL with `utp_cta` and 10:00:00–10:05:00 ET. Test `100ms` on 2024-08-06 alone and over 2024-08-06–07 (2). Test `1m` from 2024-08-06 through 2024-09-04, 09-05 and 09-06 for 30, 31 and 32 inclusive calendar days (3). Record returned trading dates and bar counts so partial success is visible. |
| OHLC throughput | 24 | Same eight one-minute `utp_cta` requests in each batch, one per AAPL, MSFT, NVDA, AMD, AMZN, GOOG, SPY and IBM over 2024-06-01–30, 09:30:00–15:59:00 ET. Run all eight at concurrency 1, then all eight at 4, then all eight at 8. Finish each batch before the next. Skip this phase if neither the 30-day nor the 31-day one-minute span returned complete data. |
| Flat-file entitlement | 2 | One `stock_flat_file_eod` and one `stock_flat_file_trade_quote` for the same most recent completed trading date whose file is ready within the seven-day window. Select the date offline before the run. Read at most one gRPC message per file with a 1 MiB decode limit, then drop the stream. Reuse the authenticated session and follow the capped client from [the stock entitlement example](../crates/praevis-thetadata-client/examples/live_p0.rs) as the reference for the same-session probe. An oversized first message shows the response began and leaves decoding unverified. A prefix probe can still start vendor file generation. Run this phase only if Joey includes both prefix probes in the approval. No full download is in the budget. |

For EOD single-day requests, set `start_date` and `end_date` to that day.
For one-day trade and OHLC requests use `date`. For multi-day OHLC use
`start_date` and `end_date` and omit `date`, which overrides the range.

### Delisted symbols and controls

| Tape | Delisted security | Active control | Historical session |
| --- | --- | --- | --- |
| UTP Tape C (Nasdaq) | `BBBY` for the original Bed Bath & Beyond Inc., before its Nasdaq suspension on 2023-05-03. [SEC filing](https://www.sec.gov/Archives/edgar/data/886158/000088615823000059/bbby-20230225.htm) · [UTP plan](https://utpplan.com/) | `AAPL` | 2023-04-28 |
| CTA Tape A (NYSE-listed) | `TWTR` for Twitter Inc., before its NYSE suspension on 2022-10-28. [NYSE Form 25](https://www.sec.gov/Archives/edgar/data/876661/000087666122000890/ruleprovisionnotice.htm) · [CTA tape guide](https://www.ctaplan.com/publicdocs/data/Market_Data_Vendor_Guide.pdf#page=24) | `IBM` | 2022-10-26 |

Record catalog membership per ticker and EOD and OHLC outcomes for the dated
security separately. A catalog match alone cannot establish issuer identity,
especially if a ticker has been reused. An absent ticker with usable dated
history shows that using this catalog alone would omit that security. An
empty or rejected historical result with a failing same-day control is
inconclusive. Two examples cannot establish delisted-universe completeness.
Keep symbol, issuer and listing dates together when building the pull list.

### Throughput and the purchase decision

Stream batches to the same local Parquet sink and configuration in each
throughput batch. Record elapsed time to the first usable batch and to
completion per RPC, batch wall time, total rows, rows per second, output
bytes, peak process memory and failures. Record receive bytes separately
if available, with the byte definition. Compare completed batches only
after checking that the same eight requests yielded matching row counts
and covered slices. One batch at each level gives a sizing estimate.
The chosen concurrency should fit measured memory and disk, with eight
as the ceiling. This workload measures historical one-minute OHLC delivery,
so tick and full flat-file transfer rates remain unknown.

Before committing the month to a workload, record which endpoints are
entitled, which historical spans and tape samples returned data, the
delisted-symbol outcomes, and the projected request, time and disk budget
for the chosen product. Any full flat-file measurement needs separate
approval under the [live runbook](live-runbook.md).
