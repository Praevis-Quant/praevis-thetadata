# Requirements and documentation index

Baseline date: 2026-10-03. Scope: reusable authentication, Windows/Linux session persistence, the auth CLI, and verification. Market-data code is a foundation, not an accepted product requirements baseline.

| Document | Purpose |
| --- | --- |
| [Changelog](../CHANGELOG.md) | Implemented changes, kept separate from future work |
| [Agent guidance](../AGENTS.md) | Architecture, commands, working conventions, and Git workflow |
| [L1 requirements](requirements/L1-auth.md) | User and product outcomes |
| [L2 requirements](requirements/L2-auth.md) | System behavior and parent L1 links |
| [L3 requirements](requirements/L3-auth.md) | Verifiable component behavior, implementation, and checks |
| [Stock EOD L1](requirements/L1-stock-eod.md) | Defined product outcomes; implementation/acceptance planned |
| [Stock EOD L2](requirements/L2-stock-eod.md) | Typed requests, values, streams, bounds, and verification |
| [Stock EOD L3](requirements/L3-stock-eod.md) | Component owners and explicit acceptance contracts |
| [Stock EOD evidence and gates](requirements/stock-eod-evidence.md) | Source trace, Python deviations, measurement gate, and unverified vendor semantics |
| [Stock EOD acceptance matrix](requirements/stock-eod-matrix.md) | Every EOD L3 requirement, error/phase cases, passing synthetic evidence and remaining clauses |
| [**Performance architecture plan**](architecture/performance-plan.md) | **Approved direction (2026-11-03):** decisions, vendor tier facts, workload catalogue with targets, Python baseline method, target architecture, tier-tied roadmap, process simplification and the ThetaDataDx review |
| [Architecture review](research/architecture-performance-review.md) | Crate assessment, Fowler/ports-adapters, Twelve-Factor applicability and performance findings |
| [Architecture requirements](requirements/architecture.md) | ARCH L1/L2/L3: dependency boundaries and optional adapters |
| [Performance requirements](requirements/performance.md) | PERF L1/L2/L3: numeric fast path, consumer metrics and measured acceptance |
| [Enhancement requirements](requirements/enhancements.md) | EXT L1/L2/L3: protected local contracts and optional filtering/projection |
| [Contract origin register](requirements/origins.md) | Exhaustive upstream/enhancement/mixed classification, separate from status |
| [Upstream update template](upstream-update-template.md) | Compatibility and enhancement impact, tests and performance reconciliation |
| [Architecture decisions](adr/README.md) | Decisions, alternatives, and consequences |
| [Beta.1 evidence review](requirements/beta1-evidence-review.md) | Each frozen public area with its tests and live evidence, and the gaps listed explicitly |
| [User guide](user-guide.md) | Supported platforms, native-store prerequisites, resource policy and compatibility with the vendor package (beta.1) |
| [Vendor behaviours](vendor-behaviours.md) | Dated service observations and proposed error classification and opt-in read retries |
| [First market-data slice](adr/0007-first-market-data-slice.md) | Superseded by the performance plan (2026-11-03); ADRs 0008-0018 were reviewed against what shipped for beta.1 ([index](adr/README.md)) |
| [Vendor research](research/thetadata-1.0.12.md) | Evidence, contradictions, discoveries, and unanswered questions |
| [Complete Python catalogue and coverage matrix](research/python-1.0.12-catalog.md) | Every file/symbol/RPC/message, signatures/defaults/fields, and feature-to-requirement dispositions |
| [Deep source inventory](research/python-1.0.12-inventory.json) | Regenerable source hashes, AST evidence, descriptors, metadata, and examples |
| [Feature dispositions](research/python-1.0.12-dispositions.json) | Supported/planned/excluded/unresolved behavior and explicit downstream evidence/gaps |
| [Upstream source identity](research/upstream-source.md) | Attested publishing repository/commit, source hashes, and access limitations |
| [Endpoint coverage](endpoints/coverage.md) | Generated: every RPC, its vendor wrapper, Rust request, stability, decoder test and live status |
| [Stock PRO pull plan](stock-pro-pull-plan.md) | Endpoint and retention limits, coverage gaps, and a bounded entitlement, survivorship and throughput probe |
| [P1 design](architecture/p1-design.md) | Approved 2026-11-04: generated endpoints, Arrow columnar decoder, coalescing, scheduler (removed in beta.2, [ADR-0021](adr/0021-per-call-library.md)), Parquet, Python pass-through, PR sequence and decisions |
| [0.1.0 release-candidate evidence](performance/rc-0.1.0-evidence.md) | 2026-11-13: W5c re-checked against the vendor package without the scheduler (beta.2 code): at 8, 10.8× / 8.8× sync and 5.4× / 4.4× threaded (Python / Rust), so the gate holds; the live option checks passed (47 Python wrappers, 50 Rust RPCs with equal values) |
| [Options baselines D2](performance/options-d2-results.md) | 2026-11-05: W4c/W5c/W6c, vendor sync and threaded against ours (Python, Rust) at 1 and 8; every time target met for per-expiration workloads (W5c 9.8×/11.0× sync, 3.3×/3.7× threaded); memory bound not assessed; an interleaved repeat gives the same ratios |
| [Options phase plan](architecture/options-phase.md) | Started 2026-11-05: options PRO; user decisions, vendor facts re-verified for PRO, step order and targets |
| [P1 exit results](performance/p1-exit-results.md) | 2026-11-04: every P1 exit criterion with its status. a, b (within noise), c (Rust) and e met; c at the Python Polars boundary 9×; d not met (0.97× / 0.79×); incremental memory, like-for-like, 0.91× / 0.53×; one session per account (confirmed 2026-11-05) |
| [Where the time goes in a request](performance/request-timing.md) | User guide: measured waits and sizes for option requests, what they mean, and how to get the best results |
| [P1 exit results](performance/p1-exit-results.md) | 2026-11-04: every P1 exit criterion with its status. a, b (within noise), c (Rust) and e met; c at the Python Polars boundary 9×; d not met (0.97× / 0.79×); incremental memory 0.88× / 0.33× (not yet like-for-like); one session per account (confirmed 2026-11-05) |
| [P1 columnar CPU](performance/p1-columnar-results.md) | 2026-11-04: Arrow decoder vs legacy and bounded decoders; replay of the real P0 captures on the Ryzen (criterion c met for decoding: 15.9× / 10.4× less CPU than Python with Polars) and the synthetic-frame artifact explained |
| [P0 results](performance/p0-results.md) | 2026-11-03: vendor Python vs Praevis breakdown, CPU per row, time to first row, FREE limits observed, P1 design adjustments |
| [ThetaDataDx review](research/thetadatadx-review.md) | 2026-11-03 read-only review: architecture, license, vendor terms, lessons and improvements (plan H) |
| [Related project watchlist](research/related-projects.md) | Pinned ThetaDataDx review and release-planning comparison areas |
| [Project naming decision](project-naming.md) | Selected Praevis ThetaData identity, package/binary mapping and compatibility |
| [Recover research artifacts](research/upstream-source.md#recovering-the-removed-local-artifacts) | Exact wheel URL/hash and optional regeneration after local source cleanup |
| [Artifact inventory](research/vendor-1.0.12.json) | Reproducible local artifact hashes and API inventory |
| [Performance baseline](performance/auth.md) | Synthetic measurements and how to interpret them |
| [CLI startup evaluation](performance/cli-startup.md) | Before/after release comparisons for runtime startup |
| [Synthetic EOD baseline](performance/eod-baseline.md) | Rust-native loopback fixture, decoder/delivery measurements, scope and comparison procedure |
| [Initial EOD measurements](performance/eod-results.md) | Repeated Windows/WSL baseline, variability, allocation evidence and artifact hashes |
| [Bounded numeric EOD experiment](performance/eod-numeric.md) | Implementation, provisional budgets, common-harness comparisons and acceptance gaps |
| [Numeric EOD results](performance/eod-numeric-results.md) | Windows/Linux legacy, Table and numeric comparisons, regressions and retained hashes |
| [EOD resource audit](performance/eod-resource-audit.md) | Envelope preflight, capacity accounting, admission partition, running cancellation and bounded inline work |
| [EOD scheduling results](performance/eod-scheduling-results.md) | Repeated Windows/Linux inline/offload comparisons, portable default decision and retained hashes |
| [EOD benchmark policy](performance/benchmark-policy.md) | PERF-L3-008: gating workloads/metric, three-host A/A noise, approved tolerances (D-B) |
| [EOD resource calibration](performance/eod-calibration.md) | EOD-L3-023: kept defaults, effective ceilings, 16-stream and limit-sized runner measurements |
| [EOD decoder recovery](performance/eod-decoder-results.md) | alpha.2 step 2: hand-written cell reader plus fast paths; Windows/Linux runner before/after against A/A noise; gate-2 assessment |
| [EOD fault/resource calibration](performance/eod-acceptance-results.md) | Local error provenance, concurrent-stream stall/fix, slow-consumer measurements, retained regressions and policy rationale |
| [Roadmap](ROADMAP.md) | Forward-looking candidates and the preserved original review |
| [Release milestones](releases.md) | Versioned scope, exit gates, owners and release evidence checklist |
| [Release execution chart](releases.md#immediate-execution-order) | Ordered packaging, benchmark and EOD acceptance work toward alpha and stable releases |
| [Rust and Python comparison plan](performance/python-comparison.md) | Pinned comparator, equivalent consumer work, measurement protocol and performance claim gates; no results yet |
| [Known request-shape issues](endpoints/known-issues.md) | Request shapes the service refuses, with their evidence and the library's planning: option Greeks EOD over every expiration, one day per request (from 0.1.1); untested look-alikes listed |
| [Live runbook](live-runbook.md) | ADR-0022 part 4: the one live command (`scripts/live/run.sh`), weekly and before every release; what it is approved to include; Windows, WSL and Linux settings; the drift check |
| [Manual live verification](live-verification.md) | Explicit PROD/STAGE credentialed runs, private captures and offline comparison; outside CI |
| [Connection points and SVG](connections.md) | Direct HTTPS/gRPC versus planned Terminal REST/JAR and WebSocket paths, distinct errors and lifecycle |
| [Connection requirements](requirements/connections.md) | CONN L1/L2/L3 explicit modes, optional process ownership and adapter verification |
| [Subscription testing](subscription-testing.md) | Per-product/tier/connector expectations, positive/negative cases and paid-account coverage gaps |
| [Live verification requirements](requirements/live-verification.md) | LIVE L1/L2/L3 opt-in, provenance, replay and release obligations |
| [Live observation records](research/live-observations.md) | Reviewed service evidence template and synthetic comparison gaps |
| [Security assurance report](security/assurance-report.md) | For a security reviewer or approving authority: network behaviour (every endpoint and port), data handling, supply-chain and code assurance, vulnerability targets, offline installation and verification, residual risks |
| [OpenSSF Best Practices answers](security/openssf-best-practices.md) | The bestpractices.dev "passing" questionnaire, answered with evidence, ready to register |
| [Fuzzing](security/fuzzing.md) | The fuzz targets, ClusterFuzzLite runs, synthetic seeds and what is instrumented |
| [Releasing](releasing.md) | How a release runs: the release workflow, the user's tag and approval, trusted publishing, attestations and checksums, re-runs and yanking |
| [crates.io release plan](crates-io-release-plan.md) | Useful prereleases, name checks, credential verification limits and packaging gates |
| [Upstream compatibility monitor](upstream-monitor.md) | Scheduled PyPI version comparison and baseline policy |
| [Research index](research/README.md) | Frozen 1.0.12 evidence, the current 1.0.17 baseline set and other research |
| [Python 1.0.13–1.0.17 research](research/thetadata-1.0.13-1.0.17.md) | Analysis of every change since the 1.0.12 baseline: per release and cumulative, server-side behavior, Rust impact and open vendor questions |
| [Python 1.0.18 research](research/thetadata-1.0.18.md) | What changed in the vendor package's 1.0.18, its impact here, and the proposal the user approved on 2026-11-20 (now the baseline) |
| [1.0.12 → 1.0.18 cumulative changes](research/python-1.0.12-to-1.0.18-delta.md) | Generated exhaustive record; per-release records: [1.0.13](research/python-1.0.13-delta.md), [1.0.14](research/python-1.0.14-delta.md), [1.0.15](research/python-1.0.15-delta.md), [1.0.16](research/python-1.0.16-delta.md), [1.0.17](research/python-1.0.17-delta.md), [1.0.18](research/python-1.0.18-delta.md) |
| [Python 1.0.18 catalogue](research/python-1.0.18-catalog.md) | Previous baseline: every item with its disposition and traceability; [inventory](research/python-1.0.18-inventory.json), [dispositions](research/python-1.0.18-dispositions.json), [vendor summary](research/vendor-1.0.18.json), [delta data and per-item history](research/python-1.0.13-1.0.18-delta.json) |
| [Python 1.0.19 alignment](research/thetadata-1.0.19.md) | Current baseline, artifact evidence, source changes and release gates |
| [Upstream update plan: 1.0.17](upstream-update-1.0.17.md) | Approved and completed update record: decisions D1–D6 (D3 corrected), steps, breaking changes and remaining follow-ups |
| [ADR-0019 timestamp precision](adr/0019-timestamp-precision.md) | Reject sub-millisecond or unknown timestamp precision instead of truncating |

Requirement IDs are permanent. L2 requirements name their L1 parents; L3 requirements name their L2 parents. Add new requirements and ADRs as scope grows; do not quietly reinterpret existing IDs. Changes to credential precedence, persisted data, store identity, or lifecycle behavior require updating the relevant ADR and tests.

Evidence labels distinguish **observed artifact behavior**, **documented vendor behavior**, **project decisions**, and **unverified vendor contracts**. A green synthetic test is not evidence that live subscription access or token lifetime has been validated.

## Requirements organization

Keep product L1 and system L2 requirements centrally under `docs/requirements/`. For the current auth baseline, retain L3 there too: its contract spans the auth library, CLI, and platform stores, and splitting it now would scatter related verification.

As independent components acquire substantial requirements, use a hybrid structure: component-owned L3 under `crates/<name>/docs/requirements/` or `apps/<name>/docs/requirements/`, linked from this central index. Cross-component L3 remains central. A requirement has exactly one canonical definition, permanent ID, parent links, owner, and verification evidence. Move definitions without duplicating or renumbering them; update the index and links. Folder hierarchy does not determine abstraction level. Do not create empty L1/L2/L3 trees for every crate.

For the startup work, AUTH-L1-004 and AUTH-L1-005 already express the product outcomes. New AUTH-L2-010/011 and AUTH-L3-019 through AUTH-L3-024 refine implementation and verification without inventing another L1.

The stock EOD slice has six L1 outcomes, twelve L2 requirements, and thirty
L3 contracts, all centrally defined with explicit owners and planned verification.
The repository checker validates canonical definitions, duplicate/undefined IDs,
namespace levels, and immediate-level parent links for AUTH and new namespaces,
including future component requirements directories. Canonical table rows start
with a bare ID; L2/L3 rows put parents in the second cell. Reference tables use
links or prose rather than duplicate defining rows. These structural checks do
not validate that tests passed or that evidence supports a behavior claim.

ARCH/PERF/EXT add 36 proposed requirements across all three levels, initially
kept central because they span components. Each has a classified origin,
owner and planned verification. Every canonical requirement and numbered ADR
must appear exactly once in the origin register. Classification checks do not
prove runtime noninterference or measured speedups. ADR-0014 defines the additive
numeric-batch API; the EOD Table representation remains a compatibility adapter.
