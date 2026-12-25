# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versioned releases will follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Future work and undecided requirements are tracked in [docs/ROADMAP.md](docs/ROADMAP.md).

`0.1.0-alpha.1` was the first published prerelease (crates.io, tag
`v0.1.0-alpha.1`, 2026-11-02 UTC), followed by `0.1.0-alpha.2` (tag
`v0.1.0-alpha.2`, 2026-11-03 UTC) and `0.1.0-alpha.3` (tag `v0.1.0-alpha.3`,
2026-11-08), then `0.1.0-beta.1` (2026-11-11) and `0.1.0-beta.2`
(2026-11-12), both also on PyPI, **`0.1.0`, the first supported
release (2026-11-13)**, then `0.1.1` and `0.1.2` (both 2026-11-14), and
`0.1.3` (2026-11-16), the first published by the release workflow, and
`0.1.4` (2026-11-19) and `0.1.5` (2026-11-22). Each release heading covers the entries
below it, down to the previous release. The Python compatibility baseline is separately
tracked in [the protocol manifest](crates/praevis-thetadata-proto/schema/manifest.json).

## [Unreleased]

## [0.2.0] - 2026-12-26

### Changed

- Adopt ThetaData Python 1.0.19 as the compatibility baseline. The protocol
  now has 97 RPCs and the Python package retains all 83 RPC wrappers.
- Remove the generated Rust bindings for `GetFutureFlatFileTradeBbo`,
  `GetFutureFlatFileEod` and `GetFutureFlatFileBbo`, which were removed
  upstream. Update the release consumers and coverage inventory.
- Refresh the vendor comparator to 1.0.19. It now declares
  `python-dotenv` and requires `grpcio>=1.80.0`.

### Added

- All vendor-named Python methods accept keyword-only `timeout`.
  `Client(timeout=...)` supplies an inheritable default and each call can
  override it. The deadline covers the whole response per RPC.
- `Client.close()` cancels that handle's active requests and prevents
  further requests on it. Other handles sharing the session remain usable.
- Rust's `QueryStream::to_parquet_until` and `JobStream::to_parquet_until`
  accept a cancellation future and clean up partial output when it
  resolves before EOF.
- `exclusive` for stock and option trade/quote flat-file queries. The
  optional field is present on the wire when true.

### Documentation

- Record the vendor's December 1 support guidance for `no_data`, NDX and
  NDXP history, Greeks snapshot overrides and the 1.0.18 packaging issue.
- Record verified upstream artifacts and the protocol and wrapper delta.
  See [the 1.0.19 research record](docs/research/thetadata-1.0.19.md).

## [0.1.6] - 2026-12-19

### Added

- Python query errors expose diagnostic `scope` metadata. Collected,
  unplanned option quote and stock EOD reads can opt into bounded retries
  for gRPC cancellation before any response data, with attempt counts.
  Retry defaults to off. See [Vendor behaviours](docs/vendor-behaviours.md).

### Fixed

- **A job's timeout now covers the strike list request its plan makes**
  (0.1.5 review F8). An all-strike fine `option_history_quote` job lists
  the expiration's strikes before splitting; that request ran without the
  job's options, so `job_with` (and Python's planned calls) with a 0.3 s
  timeout waited for it, 1.5 s against the emulator's delay. It now runs
  with the job's timeout and idle timeout.
- **`praevis-thetadata-stream`: `close()` and drop no longer hang when the
  event queue is full as the socket ends** (0.1.5 review F5). The reader
  delivered the final `Disconnected` event, and with `Overflow::Block`
  every event, with a blocking send, while `close()` or drop waited for the
  reader to finish. It now waits for queue space only until it is asked to
  stop. Both overflow modes keep their behaviour otherwise; `Block` still
  delivers every event while the stream is open.
- **The release SBOMs list exactly what each artifact is built from**
  (0.1.5 review F6). They were made from the workspace's unified
  dependency graph, so the auth, client and wheel SBOMs listed `keyring`
  and D-Bus, and those and the CLI's listed `openssl`, none of which those
  artifacts contain. Each SBOM is now limited to its package's own build
  (`cargo tree -p <package> -e normal --target all`), and the release
  fails if a built crate is missing from it.
- **The Parquet sink never replaces or corrupts a file it does not own**
  (0.1.5 review F9). It wrote to a fixed `<name>.partial`, opened with
  truncation, so two sinks on one target shared it and the first's
  finished file could be unreadable; a symlink there was followed and its
  target truncated; and without `overwrite`, a target that appeared after
  `create` was still replaced. The partial file is now new and unique to
  each sink (`<name>.<pid>-<n>.partial`, created with `create_new`), and
  without `overwrite` `finish` moves it into place only if the target
  still does not exist (`SinkError::Exists` otherwise; a hard link, so it is
  atomic where the file system has them). With `overwrite`, the move is one
  atomic rename. Python's `to_parquet` behaves the same.
- **CLI: an invalid `--profile`, `--auth-url`, `--insecure` combination or
  `--timeout` now exits 2**, the documented code for argument errors
  (AUTH-L3-013; 0.1.5 review F10). They exited 1, as operational errors.
  This changes an exit code of the supported CLI to the one its README and
  requirements always stated. The auth configuration is now checked before
  credentials are read and before any runtime starts (AUTH-L3-019), so a bad
  URL is reported as such rather than masked by a credentials error.
- **Python: a timeout too large for a duration raises `ValueError`, not
  `PanicException`** (0.1.5 review F11). `timeout=1e20` on `query`, `job`
  or `to_parquet` panicked in the conversion, and `PanicException` is not
  caught by `except Exception`. The per-call options now convert as the
  constructor does, and refuse a value that rounds to zero.
- **The assurance claims match the evidence** (0.1.5 review F12):
  - two new fuzz targets, `legacy_table` (the legacy table decoder) and
    `grpc_framing` (the gRPC length-prefix framing guard, in fuzzer-chosen
    transport chunks, with its invariants asserted); they had none;
  - the repository check now counts every unsafe site in shipped source and
    allows exactly the two audited ones; it only read the crate-root
    attributes before;
  - the report records the weekly fuzz run's first run (2026-11-22).

### Added

- **`AuthConfig::validate()`** (auth): the configuration checks
  `AuthClient::new` makes, without I/O or a runtime.

### Release

- **The release pipeline follows the organisation's release standard**
  (Praevis-Quant/.github `docs/TRUSTED-PUBLISHING.md`, adopted 2026-11-22,
  binary variant):
  - **Job ids:** `gate` and `publish` replace `check` and `publish-crates`;
    the display names are unchanged.
  - **The gate** also requires an annotated tag, reads every CI run for the
    commit, checks that the publishable crates are the release set, and
    requires a dated CHANGELOG entry and release notes in
    `docs/releases/vX.Y.Z.md`. That file is the whole release body, and its
    first heading is the title.
  - **Signing:** attestations are signed only on a `v*` tag push.
  - **The GitHub release** is drafted, checked, completed and only then
    published, and a re-run never replaces an asset.
  - **Concurrency:** a tag run is never cancelled, and a superseded pull
    request run is.
  - **Lockfiles:** a test checks that every lockfile has the workspace
    version.
- **Attestations come from `actions/attest`** (v4.2.2, pinned by SHA)
  instead of the deprecated `actions/attest-build-provenance` and
  `actions/attest-sbom`, which only wrapped it. The predicate types (SLSA
  provenance v1, CycloneDX), the subjects, the bundles and the verification
  commands are unchanged.
- **Every release is verified from the outside after publishing** (user
  request 2026-11-22): a `verify` job runs on a native runner for each of
  the eight release targets. Each leg checks every asset against
  `SHA256SUMS` and GitHub's digests, verifies every provenance and SBOM
  attestation for the release tag (online and offline), and runs that
  platform's CLI. One leg also checks the release body, crates.io and PyPI
  against the attested files, docs.rs, and clean `cargo install` and
  `pip install`. The proof is uploaded per target, and publication records
  cite it ([releasing](docs/releasing.md)).

### Security and dependencies

- **serde_json 1.0.157** addresses RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650. The repository has no `RawValue` deserialization
  path. Login subscription fields deserialize into `serde_json::Value`,
  and the affected parser branch requires the `raw_value` feature,
  which the original locked builds did not enable. Downstream builds
  that enable that feature through Cargo feature unification need a
  patched resolution. [Exposure review](https://github.com/Praevis-Quant/praevis-thetadata/pull/270)
- **Parquet 60.2.0** addresses RUSTSEC-2026-0595. Our sink uses neither
  encrypted Parquet nor Bloom filters, so it does not expose Bloom
  filters through the affected writer. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0595.html)
- **Yanked dependencies:** refresh `pin-project-lite` to 0.2.19 and
  `serde`, `serde_core` and `serde_derive` to 1.0.230 in all three lockfiles.
- **url 2.5.9** (from 2.5.8, with form_urlencoded 1.2.3), fixing
  RUSTSEC-2026-0592: `Url::origin()` overflowed the stack on deeply nested
  `blob:` URLs. Nothing here calls it (neither this project's code nor
  reqwest, the only path to `url`), so `0.1.5` is not affected; the
  libraries' `url = "2"` requirement already admits 2.5.9 for users.

### Other changes

- Credentials files with a missing required line fail immediately (#250).
- Document exact market-data prices, IEEE 754 conversion, dated vendor
  behaviours and the Stock PRO probe plan (#254, #261, #264).
- Run startup comparisons locally and keep the CI startup baseline on
  pushes to main (#251). Record corpus-download stalls in the fuzz workflow
  (#256) and correct comments on the Rust toolchain SHA pins (#273).
- Make emulator and decoder checks reproducible by holding the busy
  scenario's requests open, exercising the zstd window limit, and building
  streaming benchmark frames without a content size (#239, #240, #249).

## [0.1.5] - 2026-11-22

**The vendor package's 1.0.18 becomes the compatibility baseline. Two
current-day defaults change; see "Behaviour change" below for the settings
that keep `0.1.4`'s results.** Published by the release workflow (run
44990591740, tag `v0.1.5` on `3579df8`) after the user approved the
`crates-io` and then the `pypi` environment: seven crates on crates.io and
[`praevis-thetadata` 0.1.5](https://pypi.org/project/praevis-thetadata/0.1.5/)
on PyPI by trusted publishing, and the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.5)
with the seven `.crate` files among its 35 assets. See the
[publication record](docs/crates-io-release-plan.md#publication-record-015).

### Release

- **Version `0.1.5`** across the workspace, with the wheel at `0.1.5`. The
  READMEs' exact pins for proto and stream move to `=0.1.5`.
- **Published by the release workflow,** as for `0.1.4`
  ([checklist](docs/crates-io-release-plan.md#015-publication-checklist-prepared-2026-11-21)).
- **The seven crates are attested release artifacts.** The isolated build
  packages them (`cargo package`, in publish order), a second runner on
  another architecture must reproduce every `.crate` byte for byte, and
  they are listed in `SHA256SUMS`, covered by the signed provenance and
  attached to the GitHub release (35 assets). Publishing uses the build's
  exact toolchain, checks the crates it packages against the attested ones
  before uploading anything, and downloads each published crate back from
  crates.io to compare, failing before the GitHub release on any
  difference ([releasing](docs/releasing.md)).
- **The provenance bundle is named `praevis-thetadata-<version>.intoto.jsonl`**,
  the suffix OpenSSF Scorecard recognises; its content is unchanged
  ([releasing](docs/releasing.md)).

### Dependencies

- **rustix 1.1.6** (from 1.1.5), fixing RUSTSEC-2026-0486 (unsound xattr
  functions). It is build- and test-time only (through `tempfile`, for
  `prost-build` in the proto crate's build script), not in the shipped
  executables, wheels or the crates' runtime dependencies.
- **zbus, zvariant, zvariant_derive and zbus_names are gone from the
  lockfile** (RUSTSEC-2026-0370 to -0372, unmaintained). They were never
  built: keyring's `crypto-rust` feature also names the unused
  `secret-service` backend, and Cargo lists such a feature's target in
  `Cargo.lock` anyway. The Linux store now enables `crypto-rust` on
  `dbus-secret-service` (the same crate and version) instead. The Linux
  store is unchanged: the Secret Service over a vendored libdbus, the
  secret encrypted on the session bus. Fifty lock-only packages leave
  `Cargo.lock`; no built dependency changes on any platform.
- **Every pip install in CI and the release workflow is pinned:** the CI
  tooling from a hash-pinned `tools/requirements.txt` (compiled by
  `pip-compile` from `tools/requirements.in`) with `--require-hashes`, and
  our own wheel by its file path from no index, so OpenSSF Scorecard's
  Pinned-Dependencies check finds no unpinned pip install. The Python
  package's build and test locks are compiled by pip-tools too, so
  Dependabot keeps them current; the version-matrix lock is now one per
  Python version, each in its own directory
  (`requirements-matrix/<python>/requirements.txt`, because Dependabot
  recompiles a directory's locks with a single Python), with the same pins. The live-check runner installs its wheel by path too.
- **cargo-deny now checks every crate, on every platform,** for
  unmaintained and unsound advisories. Before, it checked
  only direct dependencies, which let rustix 1.1.5 through.

### Changed

- **The compatibility baseline is the vendor package's 1.0.18** (user
  decision 2026-11-20; [research](docs/research/thetadata-1.0.18.md)). Its
  protocol descriptor is byte-identical to 1.0.17's, so no request changes
  shape, and the upstream monitor is green again.
- **Behaviour change: two vendor defaults now follow 1.0.18.** Both affect
  **current-day requests only** (per the vendor's OpenAPI); historical
  requests are unchanged. They apply to the generated Rust requests,
  `dispatch` and the Python methods alike.
  - **Trade Greeks** (`option_history_trade_greeks_*` and
    `option_history_binomial_trade_greeks_*`, nine requests):
    `perf_boost_intraday` now defaults to `true`, and is sent. The service
    then looks up the underlying price at 1-second instead of millisecond
    precision. **To get `0.1.4`'s results:** pass `perf_boost_intraday=False`
    in Python, or `.perf_boost_intraday(false)` in Rust (nothing is sent, as
    before).
  - **Trade-quote** (`option_history_trade_quote`, `stock_history_trade_quote`):
    `use_time_based_trade_quote` now defaults to `false`, and is no longer
    sent. Current-day trades are then matched with the last quote before
    them, not by millisecond timestamp. **To get `0.1.4`'s results:** pass
    `use_time_based_trade_quote=True` in Python, or
    `.use_time_based_trade_quote(true)` in Rust.
- **Held back to `0.2.0`:** 1.0.18 lets `option_history_ohlc` take
  `expiration="*"`. Here its `expiration` stays a date, because widening it
  changes a public Rust field's type.
- **Not followed:** 1.0.18's login request adds a client name and version;
  ours is unchanged (user decision 2026-11-20).

### Added

- **`corporate_action_dividend` and `corporate_action_split`**, 1.0.18's new
  wrappers for the dividend and split RPCs: generated Rust requests
  (`CorporateActionDividend`, `CorporateActionSplit`, now `VendorWrapper`),
  `dispatch` names and Python methods. **Not live-verified:** no request has
  been sent to the service yet, so they are not supported until the one-time
  live check in the [ROADMAP](docs/ROADMAP.md) runs.
- **Their Rust types change shape** (they were unstable, descriptor-only
  types): `CorporateActionDividend::new(symbol, start_date, end_date)` and
  `CorporateActionSplit::new(...)` take the required parameters, with the
  dates as `NaiveDate`, as for every other wrapper. They no longer implement
  `Default`, and the `start_date` and `end_date` fields are no longer
  `String`.

## [0.1.4] - 2026-11-19

**A patch release: `chrono-tz` replaced by `jiff`, nothing else changes in
published code.** Published by the release workflow (run 44459014045, tag
`v0.1.4` on `13e029a`) after the user approved the `crates-io` and `pypi`
environments: seven crates on crates.io and
[`praevis-thetadata` 0.1.4](https://pypi.org/project/praevis-thetadata/0.1.4/)
on PyPI by trusted publishing, and the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.4).
See the [publication record](docs/crates-io-release-plan.md#publication-record-014).

### Release

- **Version `0.1.4`** across the workspace, with the wheel at `0.1.4`. The
  READMEs' exact pins for proto and stream move to `=0.1.4`.
- **Published by the release workflow,** as for `0.1.3`
  ([checklist](docs/crates-io-release-plan.md#014-publication-checklist-prepared-2026-11-18)).

### Changed

- **chrono-tz is replaced by jiff** (user approval 2026-11-18). RustSec
  marked chrono-tz unmaintained (RUSTSEC-2026-0555). Core now takes New
  York's UTC offset from jiff 1.0's bundled time-zone database (never the
  host's zoneinfo) and formats as before: timestamps are unchanged, and the
  boundary tests, including the 2026-03-08 and 2026-11-01 transitions, pass
  unchanged, with two more cases (summer time, and the last day of the
  range, past jiff's latest instant). chrono-tz, phf, phf_shared and
  siphasher leave the build; jiff, jiff-core and jiff-tzdb join it. Its
  advisory acceptance is removed from `deny.toml`; chrono's stays, until
  2027-02-18, with the 0.2.0 plan in the ROADMAP.

## [0.1.3] - 2026-11-16

**A patch release, and the first published by the release workflow**
(`trusted-publishing.yml`, run 43857290715, tag `v0.1.3` on `f694035`), after
the user approved the `crates-io` and `pypi` environments: seven crates on
crates.io and [`praevis-thetadata` 0.1.3](https://pypi.org/project/praevis-thetadata/0.1.3/)
on PyPI by trusted publishing, and the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.3)
with every artifact, its SBOMs, `SHA256SUMS` and signed attestations. See
the [publication record](docs/crates-io-release-plan.md#publication-record-013).
- **The fixes:** `job()`, Python's planned calls and `describe()` split
  option binomial Greeks EOD over every expiration one day per request,
  as the vendor documents; and the gRPC client no longer panics when the
  application also enables rustls's aws-lc-rs provider.
- **Added:** the native session store on macOS; prebuilt CLI executables
  for eight targets; wheels for eight platforms (were two).
- **API:** no change.
- **Unpublished tooling below:** the emulator, the scenarios, the drift
  check, the TLS provider test and the release workflow.

### Release

- **Version `0.1.3`** across the workspace, with the wheel at `0.1.3`. The
  READMEs' exact pins for proto and stream move to `=0.1.3`.
- **Published only by `.github/workflows/trusted-publishing.yml`** (user decision
  2026-11-15; [docs/releasing.md](docs/releasing.md)): on a `v*` tag the
  user pushes, after the user approves the `crates-io` and `pypi` environments. The same
  seven crates in the same four waves, then eight wheels to PyPI, both by
  trusted publishing with no tokens, then the GitHub release
  ([checklist](docs/crates-io-release-plan.md#013-publication-checklist-prepared-2026-11-15-the-release-workflow)).
  - **Built on native runners:** the CLI for Windows x86_64 and arm64,
    Linux glibc (manylinux_2_28) and static musl for x86_64 and aarch64,
    and macOS Intel and Apple silicon; the wheels for the same platforms
    (manylinux_2_28 and musllinux_1_2). Each executable runs `--version`,
    and each wheel is installed and smoke-tested on its platform.
  - **Checksums and provenance:** `SHA256SUMS` over the 16 artifacts and
    a signed build-provenance attestation for each; PyPI attestations.
  - **A gate:** the tag must match the workspace version, and its commit
    be on `main` with CI green. A manual run is a dry run that builds and
    attests without publishing.
  - **AGENTS.md:** agents never publish, never push `v*` tags and never
    approve the environment.

### Added

- **The native session store on macOS:** the auth crate's `native-store`
  feature, and the CLI's `auth --save`, `status` and `logout`, use the
  user's default Keychain (a generic password; the service is the store's
  target, the account the profile). Before, macOS returned
  `UnsupportedPlatform`. User approval 2026-11-15: it adds
  security-framework 2.11 and core-foundation 0.9 on macOS only.
- **A real native-store round trip in CI** (save, read, delete) on Windows
  (Credential Manager), Linux (a temporary gnome-keyring in its own D-Bus
  session) and macOS (a temporary keychain), and a macOS job that builds
  the CLI.

### Fixed

- **The gRPC client panicked when the application also enabled rustls's
  aws-lc-rs provider** ("Could not automatically determine the
  process-level CryptoProvider"), as `praevis-data` hit through
  `object_store`'s AWS support. With both providers compiled in and none
  installed, tonic asked rustls for the process default.
  - **The fix:** tonic's `tls-ring` feature. When the application installed
    no process default, the client builds its TLS configuration with ring
    explicitly; an installed default is still used. The auth client's
    reqwest already behaved so. No new package enters the build.
  - **Test:** `tools/tls-providers`, a consumer with both providers enabled
    in its own workspace, connects over TLS to the emulator (through its
    own terminator with an explicit provider) and builds the auth client.
    It fails without the fix. CI runs it on Linux.

- **`job()` sent option binomial Greeks EOD over every expiration as one
  request over several days.** The vendor documents that any expiration
  `*` must be requested day by day (the 1.0.17 docstring and the v3
  operation page, as for Greeks EOD, whose refusal was observed in
  `0.1.0`). The same went for Python's planned calls and `describe`.
  - **The fix:** the planner splits `OptionHistoryBinomialGreeksEod` one
    day per request when the expiration is `*`, as `0.1.1` did for Greeks
    EOD. One expiration keeps the 366-day split.
  - **Not observed yet:** the emulator refuses the multi-day shape with
    `InvalidArgument`, assumed from Greeks EOD, and the new
    `binomial-greeks-eod-every-expiration` scenarios record the real code
    live; the drift check now takes the expected code from the model.

## [0.1.2] - 2026-11-14

**Requests by name, additive.** Published with the user's approval to
crates.io from `938fa9e` (tag `v0.1.2`), and to PyPI as
[`praevis-thetadata` 0.1.2](https://pypi.org/project/praevis-thetadata/0.1.2/) (wheels only; the same wheels are
attached to the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.2)). See the
[publication record](docs/crates-io-release-plan.md#publication-record-012).
- **Published code:** the client gains `dispatch`. The Python package's
  calls now go through it, with no change to the Python API, its
  conversions or its messages.
- **Nothing else changes** in published code since `0.1.1`; the rest is
  tooling and records.

### Release

- **Version `0.1.2`** across the workspace, with the wheel at `0.1.2`. The
  READMEs' exact pins for proto and stream move to `=0.1.2`.
- **The same publish set and order as `0.1.1`:** seven crates, then the
  two wheels to PyPI by hand, then a tag and a GitHub release that is not
  a pre-release ([checklist](docs/crates-io-release-plan.md#012-publication-checklist-and-order-prepared-2026-11-14)).
- **The client release consumer** also dispatches a request by name, plans
  it, and reads a typed default, so the archive check covers `dispatch`.

### Added

- **`praevis_thetadata_client::dispatch`: requests by name at runtime**
  (asked for by the `praevis-data` service). This is additive public API.
  - **`dispatch(name, params, runner)`** builds the typed request from a
    vendor wrapper name or an RPC name, and runs it with your **`Runner`**.
  - **`Params`** is a non-Python parameter source: `take(name, kind)` returns
    a closed `ParamValue`, and `finish()` rejects unknown names. Whole
    numbers are range-checked to the requests' 32-bit fields, never
    truncated.
  - **`params(name)`** gives each parameter's name, kind, whether it is
    required, and the vendor default: as a value (`default_value()`, with
    `_fmt_time` resolved; passing it builds the same request as omitting
    the parameter) and as written (`vendor_default`).
  - **`stability(name)`** keeps the 19 descriptor-only RPCs unstable however
    they are reached.
  - **`ENDPOINTS`** lists each endpoint as an `EndpointName`: `wrapper`
    (`None` for a descriptor-only RPC), `rpc`, and `name()`, the one to
    call it by. The Python package's `endpoints()` keeps its published
    `""` form.
  - **Not normalised, not split:** values are sent as given, as the vendor
    package sends them (`09:30` and `09:30:00` differ; the defaults' form
    is canonical), and a dispatched request is one request. A runner can
    split it with `plan()`, or run it as a job.
  - **Changed after the `praevis-data` trial at `4fa1395`** (unpublished):
    `ENDPOINTS` had `""` as the wrapper name of descriptor-only RPCs, and
    the default was text only.
  - **Non-exhaustive:** `ParamValue`, `ParamKind`, `ParamInfo`,
    `ParamError` and `DispatchError` are `#[non_exhaustive]`.
  - **One generator:** it produces this module, and the Python bindings now
    use it (their own generated dispatch is gone). Their conversions and
    error messages are unchanged.
  - **Left out:** a value-changing versus selector flag per parameter. The
    vendor wrappers carry nothing that says which is which, and classifying
    by name would be a guess.

## [0.1.1] - 2026-11-14

**A patch release with one fix to published code.** Published with the
user's approval to crates.io from `2f5d8fe` (tag `v0.1.1`), and to PyPI as
[`praevis-thetadata` 0.1.1](https://pypi.org/project/praevis-thetadata/0.1.1/) (wheels only; the same wheels are
attached to the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.1)). See the
[publication record](docs/crates-io-release-plan.md#publication-record-011).
The `Unreleased` dispatch API above is not in it.
- **The fix:** `job()`, Python's planned calls and `describe()` split option
  Greeks EOD over every expiration one day per request. The service refuses
  it over several days ([known issues](docs/endpoints/known-issues.md)).
- **API:** a new provided method on the sealed `Endpoint` trait,
  `split(&self)`, defaults to `SPLIT`. Nothing that compiled against
  `0.1.0` breaks.
- **Everything else below** concerns unpublished tooling: the live runner,
  the live script, the emulator and the scenarios.

### Release

- **Version `0.1.1`** across the workspace, with the wheel at `0.1.1`. The
  READMEs' exact pins for proto and stream move to `=0.1.1`.
- **The same publish set and order as `0.1.0`:** seven crates, then the
  two wheels to PyPI by hand, then a tag and a GitHub release that is not
  a pre-release ([checklist](docs/crates-io-release-plan.md#011-publication-checklist-and-order-prepared-2026-11-13)).

### Fixed

- **`job()` sent option Greeks EOD over every expiration as one request
  over several days,** which the service refuses with `InvalidArgument`.
  The same went for Python's planned calls and `describe`. The 2- and 5-day
  ranges were refused and one day answered (2026-11-13,
  [known issues](docs/endpoints/known-issues.md)).
  - **The fix:** the planner now splits `OptionHistoryGreeksEod` one day at
    a time when the expiration is `*`. A single expiration keeps the
    366-day split.
  - **API:** a new provided method on the sealed `Endpoint` trait,
    `split(&self)`, defaults to `SPLIT`, so nothing breaks.
  - **Untested look-alikes:** binomial Greeks EOD and at-time trade and
    quote also take `*` with a 366-day split. They are listed as unverified,
    not changed.
- **The emulator plays the refusal** (`refusals_by_shape` in `model.json`).
  The scenarios check it in both runners: the whole week is refused, and
  the job answers in five parts. The drift check expects the refusal until
  a live run stops seeing it. The emulator now also reads an option
  request's expiration from its `contract_spec`, and treats an empty plain
  string field as unset.
- **`live_p0` panicked on a malformed date argument.** It now validates
  every date argument (`--date`, `--expiration`, `--snapshot-expiration`,
  `--flat-file-date`) while parsing.
  - **Accepted:** `YYYY-MM-DD` and `YYYYMMDD`, as Python's
    `date.fromisoformat` does, so the Python runners take the same values.
    Dates are normalised to ISO.
  - **Anything else** is a usage error naming the argument, with exit code
    2, instead of a panic. The 0.1.0 release-candidate run hit that panic
    on `20261113`. A manual runner, not published code.

- **`scripts/live/run.sh` passed today's snapshot expiration as `yyyymmdd`.**
  `live_p0` requires ISO dates and panicked on it, as the operator's script
  did in the 0.1.0 release-candidate run (a live script, not published code). It now passes `YYYY-MM-DD`, as
  the flat-file date already did.

## [0.1.0] - 2026-11-13

**The first supported release.** Published to crates.io from `d056e83`
(tag `v0.1.0`), and to PyPI as
[`praevis-thetadata` 0.1.0](https://pypi.org/project/praevis-thetadata/0.1.0/) (wheels only; the same wheels are
attached to the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0)). The release-candidate evidence
passed the same day. See the
[publication record](docs/crates-io-release-plan.md#publication-record-010). The
[declared surface](docs/releases.md#010-scope-record-user-2026-11-12) is the
beta.1 freeze scope as amended by beta.2, and it ships with the
[known gaps](docs/releases.md#known-gaps-shipped-in-010) listed. See the
[release-notes draft](docs/release-draft-0.1.0.md) and the
[release-candidate evidence](docs/performance/rc-0.1.0-evidence.md).

### Release

- **Version `0.1.0`** across the workspace: every crate version, internal
  pin, release-consumer pin, README install line and the lockfile. The
  Python wheel follows as `0.1.0`. A final release needs no `--pre` and no
  exact pin, except for the unstable proto crate and the experimental
  stream crate, which the READMEs say to pin exactly (`=0.1.0`).
- **The same publish set as the betas:** seven crates on crates.io. The two
  Python wheels go to PyPI by hand (`twine`) and to the GitHub release. No
  sdist. The emulator and scenario crates are `publish = false`.
- **Supported, not frozen-for-beta:** the READMEs, the user guide and the
  crate descriptions now state the supported surface. There is no breaking
  change without a new minor version and release notes.
- **Wording sweep:** no scheduler, retry or default timeout left in what
  users read.
  - The client's crates.io description said "a tier-aware scheduler" and
    "Experimental".
  - `options-phase.md` cited a 300 s default timeout.
  - Requirement EOD-L3-018 and the EOD evidence table stated the former
    300 s and 60 s defaults.
  - The docs index described the P1 scheduler without its removal.
- **`docs/crates-io-release-plan.md`** gains the 0.1.0 publication checklist,
  and **`docs/release-draft-0.1.0.md`** drafts the GitHub release text.

### Summary since 0.1.0-alpha.3

- **beta.1 (2026-11-11), the API freeze:**
  - **Scope:** auth, core, arrow with Parquet, the client's
    `query()`/`job()`/`RequestOptions`/endpoints, the CLI and the Python
    package.
  - **The deferred items closed:**
    - item 5, `Price::numeric_cmp` and `numeric_eq`;
    - item 8, transport buffering: the client assembles each message
      itself, so the Rust heap is bounded by configuration plus the
      messages in flight.
  - **Evidence for the frozen surface:** an evidence review, a user guide,
    runnable examples for partial results and cancellation, install
    outside the workspace, and a review of the error categories.
  - **First on PyPI:** `praevis-thetadata` was published to PyPI for the
    first time.
  - **Fixed:** closing a stream no longer loses its unsubscribes.
- **beta.2 (2026-11-12), one deliberate breaking change**
  ([ADR-0021](docs/adr/0021-per-call-library.md)):
  - **Removed:** retry, the account-wide scheduler and rate limit, and the
    default timeouts.
  - **Added:** `QueryError::Busy`.
  - **Changed:** a job's concurrency is its own, defaulting to the tier's
    documented limit.
- **0.1.0:**
  - **The declared surface and known gaps,** recorded with the user's
    decision of 2026-11-12.
  - **The release-candidate evidence:** the vendor speed comparison was
    re-checked without the scheduler. At 8, ours is 10.8x (Python) and 8.8x
    (Rust) the synchronous vendor package, and 5.4x and 4.4x the threaded
    one.
  - **Test infrastructure, none of it published**
    ([ADR-0022](docs/adr/0022-emulator-and-dual-target-scenarios.md), below):
    an emulator of the documented interfaces, one scenario suite for the
    emulator and live targets, a drift check, and a scheduled live run
    with its runbook.

### Added

- **`praevis-thetadata-emulator`** ([ADR-0022](docs/adr/0022-emulator-and-dual-target-scenarios.md)):
  a dev-only workspace crate (`publish = false`) emulating the documented
  interfaces for tests. This first step is the gRPC side:
  - **All 100 RPCs** of the checked-in descriptor, plus the HTTP login with
    the profile's subscription fields, on 127.0.0.1 only.
  - **Profiles:** FREE, and options PRO with stocks and indices FREE.
    Refusals follow `docs/endpoints/status.json`, with the recorded code
    and tier.
  - **Rows:** synthetic values with the recorded columns from
    `docs/endpoints/schemas.json`, in both ZSTD and NONE framing.
  - **Evidence gaps:** an RPC with no recorded schema, or never probed on
    the profile, is answered `UNIMPLEMENTED` naming the gap. No schema is
    invented.
  - **`model.json`** holds everything else, each entry with its evidence.
  - **Behaviours** (`model.json`, each with its evidence), outside scripts
    and faults:
    - **one session per account:** each login issues a new session and
      ends the earlier one (`UNAUTHENTICATED`, `opt-session-001`);
    - **busy above the tier's documented concurrency:** FREE 1, PRO 8,
      `RESOURCE_EXHAUSTED` at open. This is the default, and it is stricter
      than observed: FREE served 3 at once, and an over-limit refusal was
      never seen live. A test can opt into the observed FREE 3 with
      `Concurrency::Observed` (`--concurrency observed`). `Config::hold`
      is a test control, not a model claim: it holds every answer open so
      a test can sit at the limit deterministically;
    - **`NOT_FOUND`,** identical for an unknown symbol (`NOSUCH…`) and for a
      range of weekend days (`err-notfound-001`);
    - **flat files** stream many messages of data (step G);
    - **the recorded first-row delay:** about 60 s for all-strike tick or
      1 s option quotes (`opt-sizes-002`), scaled by `time_scale`
      (`--time-scale`);
    - **optional message sizes** after the recorded histogram
      (`opt-msgsize-001`, `--recorded-sizes on`).
  - **The Terminal side** (`praevis_thetadata_emulator::terminal`), its
    documented interfaces only, with no JAR internals and no FPSS:
    - **WebSocket `/v1/events`:**
      - every stream request, unsubscribes included, is answered
        `REQ_RESPONSE` `SUBSCRIBED`;
      - quotes for subscribed contracts;
      - the full trade stream, with a quote and an OHLC per trade;
      - heartbeats about once a second, and the close handshake.
    - **Rates and delays are the recorded ones,** with the first-event delay
      and the heartbeat scaled by `time_scale`.
    - **The REST list request** answers 200 until another login ends the
      Terminal's historical session, then 478 (`w10-conflict-001`).

- **`praevis-thetadata-scenarios`** ([ADR-0022](docs/adr/0022-emulator-and-dual-target-scenarios.md)
  part 2): one set of end-to-end scenarios run against
  `--target emulator` or `--target live`, in Rust (the crate's binary) and
  in Python (`python/scenarios.py`, through the package).
  - **What they cover:** login and tier, `query`, `job` with its
    concurrency, Parquet output, the vendor-named methods and `batches`,
    the tier refusal, identical `NOT_FOUND` for an unknown symbol and an
    empty range, and cancellation. Rust also covers busy above the limit
    and a second login (emulator only), and the full trade stream.
  - **They assert properties, never values:** rows arrive, columns equal
    `schemas.json`, error kinds are as expected, the stream does not drop.
  - **The report** holds outcomes, codes, column kinds and timings, under
    the ignored `artifacts/`, for the drift check.
  - **The emulator target runs in CI** on Linux and Windows. **The live
    target never does:** it needs `--confirm-live`, takes the key from
    `THETADATA_API_KEY` only, and skips the emulator-only scenarios
    (no over-limit requests, no second login, no gated flat files).
- **`tools/emulator_drift.py`** (ADR-0022 part 3): compares live scenario
  reports with the emulator's model (`schemas.json`, `status.json` and
  `model.json`).
  - **What it checks:** column kinds, gRPC codes, the account's tier,
    failed scenarios, and the first stream event's timing (within a
    factor, default 5).
  - **What it reports:** every difference is a finding for a person to
    review, printed and written under the ignored `artifacts/drift/`.
  - **What it never does:** it never changes the model. It treats a
    report from the emulator target as no evidence, and it exits 0
    unless `--strict`.
- **The live runbook and one command** ([`docs/live-runbook.md`](docs/live-runbook.md),
  `scripts/live/run.sh`; ADR-0022 part 4). It generalises the Coordinator's
  ad-hoc scripts.
  - **What it runs:** the live scenarios, the option and the stock, index,
    calendar and interest-rate checks, the stream (discovery, latency,
    full trades), then the drift check. One private report folder per run.
  - **Parts:** `--part anytime|market|all`. The dev replay feed is allowed
    for the stream off-hours.
  - **The Terminal** is restarted only with `--terminal live|dev`.
  - **Market hours are checked:** before the market part it asks the
    service's `calendar_open_today` (the scenarios binary's
    `--market-open-check`). Off-hours, the market part is refused unless
    `--force-off-hours`. On the dev feed, only the option checks are
    skipped.
  - **The order:** login-based steps first, because our login turns the
    Terminal's REST to 478.
  - **Settings:** machine paths come from `scripts/live/settings.env`
    (ignored; see `settings.example.env`).
  - **Platforms:** Windows and WSL steps are separate. `scripts/live/wsl.sh`
    hands the account to a WSL Terminal and back.
  - **Approval:** AGENTS.md records the user's standing approval for the
    weekly and pre-release runs, and what stays excluded.

### Fixed

These come from the first live run of `scripts/live/run.sh`
(`first-anytime-001`, 2026-11-13).
- **`settings.env` was sourced by bash,** so an unquoted path with spaces
  (`C:\Program Files\...`) ran a word of it as a command and left the
  setting unset.
  - **The fix:** the file is now read as data (`scripts/live/settings.sh`):
    `KEY=VALUE` lines, values taken literally, known keys only, and an error
    with the line number otherwise. Nothing in it is executed.
- **The `cancel-midway` scenario failed live** with `PermissionDenied`. Its
  two years of stock EOD fell outside stocks FREE's history depth.
  - **Now:** it uses option EOD over 18 months (two parts at 366 days).
    Rust runs it only on options PRO and otherwise skips with a reason.
    Python, which sees only the account's highest tier, skips on a refusal.
- **Failed scenarios are reported by kind and gRPC code only.** That covers
  the Python scenario report's detail and the drift check's findings,
  never the service's message text.

### Changed

- **The Python consumer examples and tests run against the emulator.**
  - The `loopback_server` example is removed. Its four scenarios (`partial`,
    `slow`, `busy`, `delayed`) are now the emulator's `--fault` option.
  - `PRAEVIS_LOOPBACK_SERVER` is now `PRAEVIS_EMULATOR`.
  - CI builds the emulator binary once per OS and hands it to the Python
    version matrix.
- **The client's tests and benchmarks are served by the emulator.**
  - The fixture in `tests/support` (scripted stock EOD answers, synthetic
    tables, the one-shot login peer and the TLS variant) moved into the
    emulator as `praevis_thetadata_emulator::fixture`, with the same API.
    `tests/support` re-exports it.
  - Scripted runs keep the former fixture's single-threaded server, so
    benchmark numbers taken through it are unchanged in kind.
  - The client's build script no longer generates the fixture's server
    trait, and the client drops its `tokio-stream` dev-dependency.
  - **The client's crates.io archive no longer ships `tests/`.** They need
    the unpublished emulator, like `examples/`, which was already
    excluded. The emulator dev-dependency is path-only, so cargo strips it
    from the published manifest.
- **The stream crate's tests use the emulator's Terminal test servers**
  (scripted, recording, busy), moved from `tests/loopback.rs`. Its
  crates.io archive no longer ships `tests/` either.

## [0.1.0-beta.2] - 2026-11-12

Published to crates.io from `3bf6266` (tag `v0.1.0-beta.2`), and to PyPI as
[`praevis-thetadata` 0.1.0b2](https://pypi.org/project/praevis-thetadata/0.1.0b2/)
(wheels only; the same wheels are attached to the
[GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-beta.2)).
**One deliberate breaking change after the beta.1
freeze** ([ADR-0021](docs/adr/0021-per-call-library.md)): the library does
what one caller asks, with no retry, scheduler, rate limit or default
timeout, as in the vendor package. Everything else frozen at beta.1 is
unchanged. See the
[release notes](docs/release-draft-0.1.0-beta.2.md) and the
[publication record](docs/crates-io-release-plan.md#publication-record-010-beta2).

### Release

- **Version `0.1.0-beta.2`** across the workspace: every crate version,
  internal pin, release-consumer pin, README install line and the lockfile.
  The Python wheel follows as `0.1.0b2`.
- **The same publish set as beta.1:** seven crates on crates.io. The Python
  wheels go to PyPI by hand (`twine`) and to the GitHub release. No sdist.
- **`docs/crates-io-release-plan.md`** gains the beta.2 publication checklist
  and order. **`docs/release-draft-0.1.0-beta.2.md`** drafts the GitHub
  release text, with a migration section.

### Migration

**Rust (`praevis-thetadata-client`):**
- **The scheduler is gone.**
  - **`ThetaClient::with_scheduler(policy)`:** remove the call.
  - **A job's concurrency:** pass it per job with
    `RequestOptions::default().with_concurrency(Some(n))` (1-64; default
    `client.tier().concurrency()`).
  - **Staying within the plan across several jobs or queries at once:**
    coordinate them yourself, for example by running one job at a time or
    with a semaphore.
- **`client.scheduler_policy().concurrency`** becomes
  `client.tier().concurrency()`.
- **`ClientConfig::request_timeout` and `idle_timeout`** are now
  `Option<Duration>`, default `None`.
  - **To keep the old bounds:** set
    `.with_request_timeout(Some(Duration::from_secs(300)))` and
    `.with_idle_timeout(Some(Duration::from_secs(60)))`.
  - **Code that read these fields** must handle `None`.
- **`RESOURCE_EXHAUSTED` is `QueryError::Busy`,** no longer
  `Remote(ResourceExhausted)`, and it is not retried. To retry, wait and
  send the request again. `UNAVAILABLE` is not retried either.
- **An exhaustive `match` on `QueryError`** already needs a wildcard arm
  (`#[non_exhaustive]`). Code matching `Remote(ResourceExhausted)` should
  match `Busy`.

**Python (`praevis-thetadata`):**
- **`Client(concurrency=…, per_minute=…, retries=…)`** now raises
  `TypeError`. Pass `concurrency=` per call to `query`, `batches` and
  `to_parquet` instead.
- **`Client.scheduler`** becomes `Client.default_concurrency` (an int).
- **No default timeout.** To keep the old bounds, use
  `Client(request_timeout=300, idle_timeout=60)`. That also applies to the
  vendor-named methods.
- **A busy account** raises `QueryFailed` with kind `"busy"` (it was
  `"remote"`, code `"ResourceExhausted"`), and is not retried.

### Breaking

For `0.1.0-beta.2` (user decision 2026-11-12, ADR-0021). The library does what
one caller asks, as fast as possible. Coordinating many callers, and policy
over time, belongs in a shared data service. The vendor package has no retry,
scheduler, rate limiter or default timeout either.

- **Removed: retry at open.** `RESOURCE_EXHAUSTED` and `UNAVAILABLE` are no
  longer retried with backoff.
- **Removed: the account-wide scheduler and per-minute limiter.** Gone are
  `SchedulerPolicy` (with `for_tier` and `free_observed`),
  `ThetaClient::with_scheduler` and `scheduler_policy`. A query no longer
  waits for a scheduler slot. `ThetaClient::tier()` stays, as information.
- **Timeouts default to none.** `ClientConfig::request_timeout` and
  `idle_timeout` become `Option<Duration>`, default `None`. They can still be
  set there, or per call in `RequestOptions`. Without a timeout, no
  `grpc-timeout` is sent. Login timeouts are unchanged.
- **A job's concurrency is its own.** `RequestOptions::concurrency` takes 1
  to 64, and defaults to the tier's documented limit (`Tier::concurrency()`:
  FREE 1, VALUE 2, STANDARD 4, PRO 8), so one job alone stays within the
  plan. Jobs and queries at the same time are not coordinated, and together
  they can exceed the plan.
- **New error: `QueryError::Busy`** for the service's `RESOURCE_EXHAUSTED`
  (it was `Remote(ResourceExhausted)`). It is not retried. Python:
  `QueryFailed` with kind `"busy"`, code `"ResourceExhausted"`.
- **Python:**
  - `Client(...)` no longer takes `concurrency`, `per_minute` or `retries`.
  - `request_timeout` and `idle_timeout` default to `None`.
  - `Client.scheduler` is replaced by `default_concurrency`.
  - The vendor-named methods have no default timeout.
- **Kept:** the in-process resource bounds: `EodPolicy::concurrent_streams`
  admission, the shared byte budget, decode limits and receive windows.
  These are memory and transport safety, not vendor-rate policy.
- **Tests:**
  - **Removed:** the scheduler and retry tests.
  - **Added:**
    - a busy answer is `Busy` after one request, in `query()`, `job()` and
      Python;
    - no deadline applies, and no `grpc-timeout` is sent, unless one is set;
    - a per-call timeout still ends a slow request, which is sent at once;
    - a job's concurrency follows the tier by default, is checked (1-64)
      and caps its parts.
  - **Mutation-checked:** a restored 1 s default deadline, and a job
    concurrency pinned to 1.
  - **The cancellation examples** now check that a cancelled job sends no
    more parts. The loopback server reports its request count.

### Changed

- **ADR-0021 records the per-call principle** (user decision 2026-11-12),
  and the docs follow it.
  - **The principle:** the library does what one caller asks, with no
    retry, scheduler, rate limit or default deadline, as in the vendor
    package.
  - **Docs updated:** the user guide's differences table (timeouts, retry
    and rate limits, concurrency), the client and Python READMEs, request
    timing, AGENTS.md, and the ROADMAP's shared-service section (which now
    owns scheduling, retry, rate limiting and default deadlines).
  - **releases.md:** a beta.2 row, and a note on the beta.1 scope.
  - **Evidence review:** the gaps "retry live" and "per-call timeout live"
    become "removed" and "optional, caller-set".
  - **Superseded notes,** not rewrites, in the P1 design (§5 and D5), the
    performance plan and ADR-0010.
- **CI tests the Python package on Python 3.10, 3.11, 3.12 and 3.13,** on
  Windows and Linux.
  - **How:** a new job reuses the abi3 wheel built once per OS (no
    rebuild). It installs the wheel into a clean environment on each
    version and runs the package tests, the loopback examples included.
  - **Dependencies:** they come from a new hash-pinned lock,
    `requirements-matrix.txt`, which resolves for Python 3.10 and later.
  - **Unchanged:** the existing 3.12 job.
  - **Closes** the evidence-review gap "CI tests Python 3.12 only".
- **CI fails on CRLF in the index.** The Verify job, on both OSes, checks
  `git ls-files --eol` for files stored as `i/crlf` or `i/mixed`.
  `.gitattributes` already keeps text as LF, and no file is stored with CRLF
  today; this keeps it that way. Working-tree CRLF on a Windows checkout is
  not checked.
- **W10 on Linux under WSL2 recorded** (`w10-wsl-*`, 2026-11-11, single
  runs, WSL label).
  - **No drops** at 10, 100 and 1,000 contracts, and on a 1,200 s full
    trade stream (3,559,208 events, 825 trades/s, about 1.7× the Windows
    close run). The exit criterion "sustained full-stream load without
    drops" is met under WSL too.
  - **The p99 was 61-68 µs, above the 50 µs target.** The p90 was 44-47 µs,
    against 17-20 µs on Windows; the p50 was unchanged. WSL2 virtualisation
    is the likely cause, not established.
  - **The target:** met on Windows, not met under WSL, open for native
    Linux.

## [0.1.0-beta.1] - 2026-11-11

Published to crates.io from `c0c3dbe` (tag `v0.1.0-beta.1`), and to PyPI as
[`praevis-thetadata` 0.1.0b1](https://pypi.org/project/praevis-thetadata/0.1.0b1/)
(wheels only; the same wheels are attached to the
[GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-beta.1)).
**The beta.1 API freeze:** see the
[scope record](docs/releases.md#beta1-scope-record-user-2026-11-10), the
[API-freeze checklist](docs/releases.md#beta1-api-freeze-checklist) and the
[publication record](docs/crates-io-release-plan.md#publication-record-010-beta1).

### Release

- **The Python package goes to PyPI** as `praevis-thetadata` `0.1.0b1` (user
  decision 2026-11-11). This supersedes alpha.3's crates.io-only decision.
  - **What:** the two CI-tested abi3 wheels (Windows x86_64, and Linux
    x86_64 `manylinux_2_28`), uploaded by hand with `twine` after the
    crates.io publish. No sdist, and no CI upload.
  - **Install:** `pip install --pre praevis-thetadata`. The same wheels stay attached to the GitHub
    release.
- **The error-category review is complete** (`err-notfound-001`, 2026-11-11).
  An unknown symbol and a range with no trading days are identical at the
  service (code, details and message), so `NoData` covering both is the
  only mapping possible. The client README and `NoData`'s documentation
  tell callers to check the symbol (list symbols) when they need the
  distinction. No error changes meaning.
- **Version `0.1.0-beta.1`** across the workspace: every crate version,
  internal pin, release-consumer pin, README install line and the
  lockfile. The Python wheel follows through maturin (`0.1.0b1`).
- **The same publish set as alpha.3:** seven crates. `praevis-thetadata-py`
  stays unpublished.
- **README notices match the freeze:**
  - auth, core, arrow, the client (except raw access) and the CLI are
    frozen;
  - the proto crate is unstable;
  - the stream crate stays experimental.
- **The client's README description** now names its surface.
- **`docs/crates-io-release-plan.md`** gains the beta.1 publication checklist
  and order.
- **`docs/release-draft-0.1.0-beta.1.md`** drafts the GitHub release text.

### Added

- **Beta.1 evidence review** (`docs/requirements/beta1-evidence-review.md`,
  checklist item 2). One table links each frozen public area to its
  synthetic tests and live evidence.
  - **Gaps, listed explicitly:** 20 vendor wrappers have no data-path
    evidence (only tier refusals), one is gated, and 17 descriptor-only
    RPCs were never probed. The retry and per-call timeouts have no live
    evidence. Live runs were on Windows only. CI tests Python 3.12 only.
- **User guide** (`docs/user-guide.md`, beta.1 checklist item 5). It
  covers:
  - supported platforms: Windows x86_64 and Linux x86_64 with glibc 2.28 or
    later; macOS and ARM are not supported;
  - native-store prerequisites: Credential Manager, and Secret Service over
    D-Bus;
  - the resource policy: the item 8 bound, not RSS;
  - the differences from the vendor Python package: exact prices,
    zone-aware timestamps, registered column types, errors, planning and
    the scheduler.
- **Install and build outside the workspace, recorded and extended**
  (beta.1 checklist item 4; `docs/crates-io-release-plan.md`).
  - **The release client consumer** now compiles the frozen client surface
    against the staged archive: generated endpoints with
    `query_with`/`job_with`, `RequestOptions`, the scheduler and
    `to_parquet`. It checks the endpoint count, the job planner and the tier
    limits offline.
  - **CI checks the declared minimum Rust version** (1.88) on Linux.
  - **The clean-environment wheel check** also runs `describe()` offline.
- **Consumer examples for partial results and cancellation** (beta.1
  checklist item 3), in Rust and Python. Both run against a synthetic
  loopback service in CI.
  - **Rust:** `query_consumer` keeps a failed `query()` stream's rows as
    partial (`collect()` is all-or-error). It cancels a `job()` mid-way by
    dropping it, and the next request then gets its slot at once.
  - **Python:** `examples/consumer_patterns.py` does the same with
    `batches()` and `cancel()`. It shows that `query()` raises and keeps no
    rows.
  - **Loopback service:** `loopback_server` (a client-crate example) serves a
    fake login and a scripted gRPC stream on 127.0.0.1.
  - **Test seam:** the Python native `Client` accepts hidden `_auth_url` and
    `_endpoint` keywords for it. They are plain HTTP on 127.0.0.1 or
    localhost only, both together, and not public API.
- **Error categories reviewed for beta.1** (checklist item 6). No meaning
  changed.
  - **The client README** documents each `QueryError` category, when it
    happens and its evidence (live or synthetic).
  - **`QueryError::NoData`'s documentation** states its frozen meaning: the
    service's `NOT_FOUND`, which on the stock EOD covers both an unknown
    symbol and a range with no trading days. A clean empty stream is not
    `NoData`.
  - **`live_p0 not-found`** sends two stock EOD requests (an unknown symbol,
    and a weekend) through `query()` and the raw stub. It records the codes,
    the status metadata key names and the details length, and whether the
    two messages and details are identical. The text goes to the private
    report only.
- **`latency --full-trades`** (stream example; W10 full-stream load). It
  subscribes to the full trade stream instead of `--contracts` and records
  per-event latency for quotes and trades on the same histogram as the
  quote runs, with drops, heartbeat gaps and the longest heartbeat
  interval.
  - **New in every report:** the Rust heap at the start of the measurement
    and its peak (global allocator only, not RSS), and counts and rates of
    events, quotes and trades.
  - **Full-trades reports:** `quotes_unsubscribed` is null, since nothing is
    subscribed by contract.
  - **For:** the peak-hours run of W10's "sustained full-stream load without
    drops" criterion, which the midday run met without these
    measurements.
- **`Price::numeric_cmp` and `Price::numeric_eq`** (deferred item 5, for the
  beta.1 freeze). They compare prices by value, exactly, whatever their
  exponents: `123.45` and `123.4500` are numerically equal.
  - **Sorting:** `prices.sort_by(Price::numeric_cmp)`.
  - **How:** at a common exponent in `u128`, or, when the exponents are 10
    or more apart, by magnitude, since an `i32` mantissa has at most 10
    digits. So there's no overflow for any exponents.
  - **Unchanged:** `==` stays representational, and `Price` deliberately
    does not implement `Ord`, which would disagree with `Eq`.
  - **Tests:** exact and extreme cases, and 20,000 pseudo-random wire-range
    pairs checked against an independent scaling oracle. Moving the
    shortcut's boundary fails them.

### Changed

- **Branch cleanup recorded** (docs only).
  - **The item-8 prototypes** are linked through their archive tags
    (`archive/exp-transport-own-framing`, `-payload-in-place`, `-windows`),
    since their branches are being deleted.
  - **#136** (the reader-assigned `Event` sequence) is closed and parked,
    not rejected: it can be reopened.
- **ADRs reviewed for beta.1** (checklist item 1). Each Proposed ADR now
  has a status and ends with a short "Beta.1 review" note saying what
  stands and what shipped differently. The original rationale is
  unchanged.
  - **Accepted:** 0011, 0012 and 0015.
  - **Accepted with revisions:** 0008, 0009, 0010, 0013 and 0014.
  - **Accepted in part:** 0018.
  - **Deferred, not implemented:** 0016.
- **The beta.1 scope is recorded** (user decision, 2026-11-10;
  `docs/releases.md`).
  - **Frozen:** auth, core, arrow with the Parquet sink, the client's
    `query()`/`job()`/scheduler/`RequestOptions`/generated endpoints, and the
    Python package (vendor-named methods plus `query`/`batches`/`to_parquet`).
  - **Also frozen:** the auth CLI (its commands, flags, exit codes and JSON
    output).
  - **Not frozen:** the stream crate stays experimental. Raw gRPC access
    (`stream_raw`, `raw_client`, `RawStream`) and the proto crate (generated
    tonic types) stay low-level and unstable.
  - **What "frozen" means before 1.0:** no breaking change without a
    deliberate new prerelease version and release notes.
- **W10 full trade stream across the close run-up recorded**
  (`w10-live-full-close-001`, 2026-11-10 20:37:54-20:57:54 UTC, Windows,
  main 06d1642; one run).
  - **Load:** 2,020,545 events, at 481 trades/s and 1,203 quotes/s.
  - **Latency:** p99 27 µs, p99.9 312 µs and a 29 ms max, from two
    consumer-descheduling bursts.
  - **Health:** 0 dropped, 0 heartbeat gaps, about 0.085 cores, and a flat
    Rust heap.
  - **The "sustained full-stream load without drops" exit criterion is met**
    on Windows. Linux remains.
- **W10 live full trade stream recorded** (2026-11-10, 16:37-16:52 UTC,
  Windows, main be5aca2; one run).
  - **Result:** 410,468 trades on 48,543 contracts in 900 s (about 456/s),
    0 dropped, about 0.08 cores. The unsubscribe was answered `SUBSCRIBED`
    on close.
  - **The "sustained full-stream load without drops" exit criterion is met
    at midday load only.** A run across the open or the last 15 minutes
    remains.
  - **Not captured:** heartbeat gaps, per-event latency and peak memory.
- **W10 live latency, clean re-run recorded** (2026-11-10, Windows, main
  7877d78, after #141; single runs).
  - **#141 confirmed:** the Terminal answered the bulk unsubscribe with
    `REQ_RESPONSE` `SUBSCRIBED`, and every run had `quotes_unsubscribed` 0.
  - **Results:** p99 was 32 / 24 / 26 µs at 10 / 100 / 1,000 contracts.
    p99.9 was 37-40 µs and the max under 1 ms at 100 and 1,000. At 10
    contracts there was one 16 ms max.
  - **The first attempt is kept**, marked as measured under leftover load.
  - **Updated:** ADR-0018, the wait-strategy write-up, the ROADMAP, the
    releases table, the options-phase step table and the research
    disposition. `Response::Subscribed`'s documentation notes that an
    unsubscribe gets the same answer.
  - **Remaining:** the live full-trade-stream run.
- **Recorded the stock, index, calendar and interest-rate run**
  (`sir-checks-001`, with `sir-checks-py-001`; 2026-11-10, options PRO with
  stocks and indices FREE; 33 requests, no stop).
  - **Entitled (10 RPCs):** stock and index list symbols, list dates and EOD,
    the calendar (today, four dates, two years) and the rate history. Each has
    values equal on the same response, and Python OK.
  - **Refused before data (19 RPCs):** each named a tier. The tiers match the
    FREE map wherever both name one.
    - Stock and index snapshot, history and at-time RPCs name VALUE or
      STANDARD.
    - The index EOD, stock EOD and stock trade-quote flat files name PRO.
  - **Python:** the status matched Rust on all 30 non-flat-file requests.
  - **Not probed:** the stock quote flat file, which stays gated.
  - **Column kinds** are registered for `GetIndexListDates`. The run is added
    to the 9 RPCs already registered, whose kinds matched.
  - **The calendar:** `GetCalendarOnDate`, refused on the all-FREE account
    naming VALUE, is entitled on this account. Which product's tier it needs
    stays unknown.
  - **Updated:** `status.json`, `schemas.json`, the coverage table and the
    subscription matrix.
- **Item 8 (transport buffering) is closed for beta.1** (decision A's gate;
  item 8 PR 4).
  - **The evidence:** option 2a on both callers (#129), the query-path
    bound test (#130), and `opt-msgsize-001`. Real messages were at most
    0.36 MiB over 1,820 messages, with none above 1 MiB (options W5c and
    W6c only; no flat files, stocks or indices).
  - **The bound, now stated in AGENTS.md, the client README, the W5 record
    and the release notes:** the Rust heap on `query()`/`job()` and the EOD
    stream is bounded by configuration, plus up to streams × `encoded_bytes`
    while messages are in flight (8 × 64 MiB worst case at PRO, about 3 MiB
    at observed sizes).
  - **Not covered:** process RSS and `stream_raw`.
  - **Held:** byte credits, until messages reach the tens of MiB.
  - **Kept:** `encoded_bytes` stays at 64 MiB.
- **ROADMAP: the reader-assigned `Event` sequence (#136) is held, not in
  beta.1** (Coordinator, to confirm with the user).
  - **The run:** in a 6-round desktop comparison, the median and the p99
    were unchanged. At 10 contracts, though, p99.9 was above 150 µs in 4 of
    6 candidate runs against 1 of 6 baseline runs, which is unexplained.
  - **Why holding is safe:** `Event` is non-exhaustive since #132, so the
    field can be added later without breaking callers.
- **Breaking (pre-beta.1): per-call request options** (API change 4 of 5).
  `query_with` and `job_with` take a `RequestOptions` instead of a
  `BatchPolicy`. It holds:
  - the batch policy;
  - an overall timeout;
  - an idle timeout;
  - for jobs, a concurrency of at most the scheduler's slots. More is
    refused with `Configuration`, and the read-ahead window scales with it.

  Each option left unset uses the client's setting.
  - **Decided and documented: the timeout covers time queued for a
    slot.** It is a wall-clock budget from submission, as
    `request_timeout` already was, so a busy scheduler cannot hold a caller
    past it. In a job, each part has its own budget. Tests:
    - a queued request fails with `Deadline` at its 300 ms budget without
      reaching the server;
    - a per-call idle timeout overrides the client's;
    - a job capped at 2 needs four rounds for 8 parts;
    - out-of-range concurrency is refused.

    Mutation-checked.
  - **Python:** `query`, `batches` and `to_parquet` take `timeout`,
    `idle_timeout` (seconds) and `concurrency` as keyword-only options.
    The vendor-named methods are unchanged.
- **Stream handles: one thread can subscribe while another waits for
  events** (API change 3 of 5).
  - **The problem:** `Stream` held a `std::sync::mpsc::Receiver`, so it was
    not `Sync`.
  - **The split:** `Stream::split()` now gives a clonable `StreamControl`
    (`Clone + Send + Sync`: subscribe, unsubscribe, stats, close) and the
    single `StreamEvents` receiver (`Send`). `Stream` keeps working as one
    owner.
  - **Closing:** a close from any handle, or dropping the events, still
    unsubscribes everything before the close frame (#114), once.
  - **Unchanged:** the reader thread and the event path, which stay free
    of allocation.
  - **Tests:** compile-time `Send`/`Sync` assertions, a cross-thread
    subscribe-while-waiting test, and close-from-any-handle tests. The
    latency harness uses the split.
- **Breaking (pre-beta.1): `Endpoint` is sealed** (API change 2 of 5). Only
  the generated requests implement it, through a private supertrait the
  generator emits. Code outside the crate still uses it as a bound, as the
  Python crate does, but cannot implement it. A `compile_fail` doctest
  checks this, and it fails if the trait is unsealed. Nothing outside the
  workspace has a legitimate need to implement it: a request is one vendor
  RPC with its exact wire mapping. Sealing also lets the trait gain items
  without breaking callers.
- **Breaking (pre-beta.1): the public API can now grow without breaking
  callers** (user-approved, 2026-11-08).
  - **Enums:** every public error, kind, status and policy enum is
    `#[non_exhaustive]`, so matches need a fallback arm.
  - **Output structs:** these are `#[non_exhaustive]` too.
  - **Configuration structs:** these are `#[non_exhaustive]` with one
    `with_<field>` setter per field (`ClientConfig::default().with_endpoint(…)`).
    Struct literals with `..Default::default()` no longer compile outside
    the crate. Assigning a field after `default()` still works.
  - **Generated requests:** all 100 are `#[non_exhaustive]`, and the
    descriptor-only ones gain field setters.
  - **Unchanged:** `Right`, `Contract`, `Root`, both `Price` types and
    `Table`.
  - **ROADMAP:** the out-of-scope shared-service section now lists the
    possible additive API and the limits by design.
- **ROADMAP: the "many workloads in one process" section is now marked
  out of scope** (user correction, 2026-11-08).
  - **Why:** this project replaces the official Python package. A future,
    separate shared data service built on this library would own
    cross-consumer scheduling, a shared read-ahead budget, fairness,
    deadlines while queued, and sessions.
  - **The licence:** any such service is for the licensee's own use only
    (Section 1(a), Exhibit A and Section 8(e)).
  - **Kept:** the code-reading observations, still marked untested. No load
    tests are planned.
  - **Also corrected:** the 1,000-workload target is removed from the item
    8 record. Item 8 stays a beta.1 gate on its own merits.
- **`live_p0 sizes` reports each request's largest encoded message and a
  size histogram** (item 8, PR 0; manual, never CI). It shows how large the
  messages that `query()`/`job()` streams assemble really are.
- **Item 8's record is extended for the query path.** There, a stream
  reads without a job slot, so option 2a removes idle retention and one
  copy, but N streams can still assemble N max-size messages at once. The
  record also holds the user's 2026-11-08 plan:
  - PRs 0, 1, 3 and 4 proceed;
  - byte credits are held until real messages reach the tens of MiB.
- **ROADMAP: "Many workloads in one process (1000 concurrent workloads)",**
  ahead of the beta.1 API freeze. It lists five concerns found by reading
  the code, untested:
  - a paused consumer holds its slot;
  - the read-ahead is per job, with no shared budget;
  - there is no fairness between jobs;
  - deadlines run while requests are queued;
  - one session serves all workloads.

  No design is selected, and load tests are to be discussed with the user
  first.
- **A query-path memory bound** (`eod_memory -- bound`, item 8 PR 3), run
  in the memory-profile workflow on Windows and Linux. It uses 8 `query()`
  streams of 24 and 64 MiB messages, in two scenarios:
  - **Drained at once:** peak growth must stay within the shared budget,
    plus 8 × `encoded_bytes`, the connection window and a margin.
  - **Stalled after one batch:** each stream may keep only its window,
    nothing message-sized.

  On `main` without 2a, the stalled streams keep 206 and 527 MiB and the
  check fails. With 2a they keep about 14 MiB.
- **The client assembles each response message itself** (item 8, option
  2a), on both `query()`/`job()` and the stock EOD stream.
  - **How:** `GuardedBody` checks each gRPC length prefix, allocates one
    exact-capacity buffer, assembles the message and parks it in a
    one-message slot, and tonic sees only an empty frame. The codec moves
    the message out instead of copying it.
  - **Memory effect:** tonic's decode buffer no longer grows to message
    size, so an idle stream keeps nothing message-sized. The copy from
    tonic's buffer is gone too.
  - **The size guard:** `GuardedBody` is now the only size guard, and its
    limit check still runs before any allocation.
  - **The tonic contract:** the design relies on tonic decoding each frame
    before polling again. A contract test checks this, and parking twice is
    an error, never a silent overwrite.
  - **Exclusion:** `stream_raw` stays on plain tonic and is documented as
    excluded.
  - **New `frame_alloc` example** (offline microbenchmark). It compares
    the old and new receive sequences per message, at 16 KiB to 2 MiB
    chunks:
    - old: a reused buffer, then `vec![0; n]` and a full copy;
    - 2a: `with_capacity` and a per-chunk copy;
    - plus zeroed and one-copy variants.
- **Alpha.3 publication recorded**
  ([record](docs/crates-io-release-plan.md#publication-record-010-alpha3)).
  It covers:
  - the seven crates and their checksums;
  - the tag and the GitHub pre-release with the two wheels;
  - the Windows and Linux post-publication checks;
  - docs.rs.

  The CHANGELOG section is dated, and the release draft and release train
  are marked published.
- **W10 thread-priority results recorded** (consumer wait strategy and
  ADR-0018; one run each).
  - **Priority:** raising the consumer's priority did not reliably change
    the Windows max.
  - **Pinning:** pinning a sleeping consumer was harmful (max up to 72 ms).
    The write-up now says not to pin a consumer that blocks.
  - **Spinning** stayed at a p99 of 6-7 µs at every setting.
  - **No library change.**

### Fixed

- **Closing a stream no longer loses its unsubscribes** (`praevis-thetadata-stream`).
  - **The bug:** closing dropped the socket right after the close frame.
    With data still arriving, the OS resets the connection instead of
    closing it, and a reset can discard the unsubscribe the Terminal has
    received but not yet read.
  - **What it caused:** on the live market on 2026-11-10, the full trade
    stream from `discover_contracts` kept arriving in the next programs.
    On loopback, 15 of 20 such closes ended in a reset.
  - **The fix:** closing now finishes the WebSocket close handshake. It
    reads and discards until the Terminal's close frame, for up to 2 s.
  - **Also:** `discover_contracts` reports the Terminal's answer to its
    unsubscribe.
  - **Recorded:** the live `--no-login` probe (first quote at 1,032 ms; the
    150 s delay did not reproduce) and the live latency runs, which were
    measured under that extra load.

## [0.1.0-alpha.3] - 2026-11-08

Published to crates.io from `7402533` (tag `v0.1.0-alpha.3`), with two new
crates, `praevis-thetadata-arrow` and `praevis-thetadata-stream`. The
Python package's wheels are attached to the
[GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-alpha.3),
not on PyPI. See the [scope record](docs/releases.md#alpha3-scope-record-2026-11-08)
and the [publication record](docs/crates-io-release-plan.md#publication-record-010-alpha3).

### Release

- **Version `0.1.0-alpha.3`** across the workspace.
- **Two new published crates:** `praevis-thetadata-arrow` (the client
  depends on it) and `praevis-thetadata-stream` (experimental). Both get
  `documentation` links. The stream crate also gets LICENSE and NOTICE
  copies, keywords, categories and an `examples/` exclusion, and joins the
  repository's package-file check.
- **The client's description** now matches its surface: typed requests for
  every RPC, Arrow query and job streams, the scheduler and Parquet.
- **The ROADMAP's CLI description follow-up is closed.** The fix had
  already shipped with alpha.2.
- **The packaging rehearsal covers all seven published crates,** in
  publication order (stream last, as wave 4).
  - **External consumers:** new ones for arrow (an exact decimal and a
    registered all-null column) and stream (a parsed quote).
  - **Archive inspection:** it now also rejects key, certificate and SSH
    key files.
  - **Python:** CI smoke-imports the abi3 wheel in a clean environment
    (checking the version and the 100 endpoints) and keeps it as an
    artifact for the GitHub release. It is never uploaded to PyPI.
  - **Linux wheel:** built inside PyPA's `manylinux_2_28` image (pinned by
    digest) instead of on the runner. It installs on glibc 2.28 or newer
    (RHEL 8, Debian 11, Ubuntu 20.04-era), and it is the wheel the smoke
    test installs.
- **A GitHub release draft** ([text](docs/release-draft-0.1.0-alpha.3.md),
  not published). It covers the wheel assets and how to `pip install`
  from them, since the package is not on PyPI.

### Fixed

- **A column that is null throughout a response keeps its type when the
  endpoint's columns are registered.**
  - **The defect:** the wire carries no column types, and the columnar
    decoder took each column's type from its first value. An all-null
    column became Arrow `Null`. For example, a closed day's `calendar_on_date`
    returned `open`/`close` as `Null` and an open day's as `Utf8`, so joining
    the two results failed. The vendor package behaves the same.
  - **The fix:** `docs/endpoints/schemas.json` registers each endpoint's
    observed column kinds (names and kinds only, citing run IDs), and the
    generated `Endpoint::COLUMNS` passes them to the decoder
    (`ColumnarDecoder::with_column_kinds`). Rust, Python and Parquet all go
    through it.
  - **Coverage so far:** the three calendar RPCs (`cal-local-001`), as
    text. Other endpoints follow as their observed schemas are recorded;
    unregistered endpoints are unchanged.
  - **Recorded in:** an addendum to ADR-0009.
- **56 more endpoints register their observed column kinds.**
  - **Source:** the private Rust reports `opt-checks-001`, `opt-same-001`
    (options PRO) and `p1-checks-001` (FREE). Names and Arrow types only,
    each RPC citing its runs. There were no conflicts across runs and no
    all-null columns.
  - **Total:** 59 RPCs, with the calendar.
  - **Recorded as observed:** the option flat files carry `strike` and
    prices as text and `expiration` and `date` as numbers, unlike the query
    endpoints.
- **Closing or dropping a `Stream` now unsubscribes what it subscribed.**
  - **The defect:** before, it only closed the socket. The Terminal's
    subscriptions are shared by all its clients, and it does not document
    dropping them when a socket closes, so they could keep arriving on the
    next connection.
  - **Where it showed:** the W10 10-contract latency runs received about
    25k quotes/s, the rate of 1,000 contracts. Leftover subscriptions are
    the likely cause; this is not yet verified on the Terminal.
  - **The fix:** the stream tracks its quote and full-trade subscriptions,
    and on close sends `add:false` for each before the close frame.
    Loopback tests cover `close` and drop, and both fail without the fix.

### Changed

- **The alpha.3 scope is recorded** ([releases](docs/releases.md#alpha3-scope-record-2026-11-08)).
  The user decided on 2026-11-07 to prepare alpha.3: crates.io only, with
  the Python wheels attached to the GitHub release and not on PyPI. The
  record covers:
  - what ships since alpha.2;
  - a disposition for each deferred item;
  - the publish set in dependency order, with the two new crates (arrow,
    stream) and the unpublished Python crate.
- **Item 8 (transport buffering) is put to the user as a decision for
  alpha.3.** The user made alpha.3 wait on it on 2026-11-03.
  - **What was found:** the new query path still keeps tonic's
    per-stream message buffer.
  - **Correction:** the W5 memory record's stated worst case omitted that
    term (up to 8 × 64 MiB at PRO), and is corrected.
  - **The options:** ship with it open and move it to beta.1 (recommended),
    or hold alpha.3 for option 2a or 2b.
  - **Decided (user, 2026-11-08): A.** Alpha.3 ships with item 8 open,
    and it stays a gate for beta.1 / 0.1.0, with "only accounted
    allocations are bounded".
- **The roadmap reflects where the project stands.** It now opens with the
  current state:
  - all 81 vendor wrappers exist as generated Rust requests and same-name
    Python methods;
  - P0, P1 and options PRO are done;
  - 50 of the 51 option RPCs are value-checked;
  - W10 is done on the dev feed.

  A new **Python parity** section lists what remains:
  - live and value checks for the 30 stock, index, calendar and
    interest-rate wrappers;
  - an endpoint-by-subscription table;
  - futures and corporate actions, which are descriptor-only and blocked on
    vendor documentation.

  The deferred items are kept, and the pre-reset stock-EOD plan is reduced
  to a short history note. The verbatim original review stays at the end,
  unchanged.
- **The Python 1.0.17 catalogue's feature dispositions match the code.**
  - **Now supported,** each linked to its implementation and tests and
    stating its limits: query wrappers, date and time, presence and
    defaults, gRPC transport, errors, conversion, prices, timestamps,
    dataframes, decoded memory, construction and flat files.
  - **Live streaming stays unresolved** as parity, with the Terminal
    WebSocket adapter linked.
  - **Unchanged:** stock EOD, query metadata (still `client=rust` only) and
    the vendor examples.
- **W10 low-rate sleep-against-spin runs recorded** (consumer wait strategy
  and ADR-0018), one run each, after a Terminal restart and with #114:
  - **Result:** at about 670 quotes/s, spinning cut the p99 from 37 to
    10 µs, for a full core against 0.027 cores, with a worse p99.9 and max.
  - **Correction:** the earlier 10-contract runs are now marked as
    inflated by leftover Terminal subscriptions.
  - **Status:** the deferral stands.
- **The decimal-statistics default now cites the upstream bug.** The `parquet`
  memory growth behind it is apache/arrow-rs#12027, fixed by #12028. The fix
  is merged but not in a release; 60.1.0 is still the latest. The sink
  documentation, the READMEs and the options-phase record now say so. A
  ROADMAP item covers what to do once a release includes the fix: bump
  `parquet`, re-run the 140M-row memory check, and, if memory stays flat,
  re-enable Decimal128 statistics by default and drop the workaround. We do
  not switch to a git dependency in the meantime.
- **The latency harness reports the contracts it actually saw:**
  `contracts_seen`, `contracts_seen_unsubscribed` and `quotes_unsubscribed`,
  so a run's real rate and contract set are visible. CI now runs the
  real-time harness's offline unit tests.
- **The stream crate's zero-allocation test counts only its own thread.**
  - **The defect:** the counter was process-wide, so it also caught libtest's
    main thread allocating while the test ran. That failed CI once on
    unchanged code (4 allocations). On one core, 34 of 1,000 runs saw 2
    such allocations, none from the measuring thread.
  - **The fix:** a thread-local flag around the measured window. The
    zero-allocation assertion is unchanged.
  - **Checks:** a self-check confirms the counter sees this thread's
    allocations, and a mutation (one allocation in `parse`) fails with
    10,000.
- **Parquet output keeps memory flat: no min/max statistics on decimal
  columns by default.**
  - **The cause:** the `parquet` writer (60.1) holds each row group's
    decimal statistics as slices of the whole written batch until the file
    closes. Its memory grew linearly: 4.3 GiB for 140M rows, 1 GiB for a
    139M-row options job.
  - **After the fix:** 25.7 MiB and 107.6 MiB.
  - **Unchanged:** every other column keeps its statistics.
  - **Opt-in:** `ParquetOptions::decimal_statistics` and Python
    `to_parquet(decimal_statistics=True)` restore decimal statistics, at
    the stated memory cost.
  - **Tests and reproduction:** a test checks flat memory over 100 row
    groups (+0.4 MiB, against +100.5 MiB with decimal statistics).
    `examples/job_memory.rs` is the reproduction.
- **Jobs keep every request slot busy.** A job now sends a part whenever a
  request slot is free, not only after the head part has been read, and
  still returns rows in order.
  - **Bound:** at most 4× the concurrency parts are open, each buffering at
    most 2 batches.
  - **Why:** the live `job()` check (`opt-split-002`) was exact but took
    14.1 s against 9.1 s for the hand-made 8-way split. The job left slots
    idle behind a slow head part (head-of-line blocking; simulated 18.4 s
    against 10.0 s).
  - `live_p0 split-probe --no-splits` runs only the references and `job()`.
    It replaces an empty `--concurrency`, which Windows PowerShell 5.1 drops.
- **The vendor-alias overhead gate (D.2) is robust to runner noise.** It
  times the direct path and the alias in 21 interleaved blocks each, in
  alternating order, and compares each side's minimum. Noise only adds
  time, so the minimum is the cleanest estimate. A mutation test checks
  that an alias costing at least 10 µs more still fails.
  - **Before:** it timed all direct calls and then all alias calls, so runner
    noise between the two phases decided the result. Windows CI measured
    -12.6 to +9.3 µs on unchanged code and failed once on noise alone.
  - **Unchanged:** the 5 µs limit.
- Added a user guide, [where the time goes in a request](docs/performance/request-timing.md): measured option request waits and sizes, what is measured versus predicted, and practical advice.
- `AGENTS.md` is now the single home for agent guidance and `CLAUDE.md` only points to it, matching aero1553, so every agent reads the same rules. Stale statements (planned PyO3, the proposed primary path, next-work status) were updated in the move; nothing else was dropped.
- **One zstd wrapper:** the workspace now uses `zstd` 0.14 (`zstd-safe` 8),
  the version `parquet` already brought in, over the same `zstd-sys` 2.1.2
  (libzstd 1.5.7). The lockfile drops `zstd` 0.13 and `zstd-safe` 7. No code
  changed. All tests and the adversarial corpus pass with their pinned ZSTD
  classifications. Before and after (aarch64, 3 alternating rounds): the
  Arrow and legacy decoders are unchanged, and the bounded decoder is 1.7-2.4%
  faster. The D-B before/after workflow is the gate.

### Added

- **Thread-priority options in the latency harness** (W10 experiment,
  user-approved 2026-11-07; harness only, no library change).
  - **`--consumer-priority`** `normal|above-normal|highest|time-critical`:
    Windows `SetThreadPriority`. Linux supports `normal` only and refuses
    the rest.
  - **`--consumer-affinity <core>`:** `SetThreadAffinityMask` or
    `sched_setaffinity`.
  - **`--process-priority high`:** Windows only.
  - **Report:** `consumer_scheduling` records the values read back from
    the OS. A setting that cannot be applied fails the run before it
    connects. No new dependencies: kernel32 and glibc are called directly.
- **The stock, index, calendar and interest-rate checks** (manual; one run
  approved by the user on 2026-11-07).
  - **Rust:** `live_p0 entitlements --set stock-index-rate` sends each of
    the 30 RPCs with a vendor wrapper in those products once, paced and
    sequential. One response per request is decoded both ways (columnar
    and legacy) and compared. A refusal keeps the server's status text in
    the private report, for a person to classify the tier.
  - **Calendar:** `calendar_open_today`, `calendar_on_date` (a weekday, a
    weekend, 2025-12-25 and the 2025-11-28 early close) and `calendar_year`
    (2025 and 2026), with their decoded rows kept in the private report.
  - **Flat files:** index EOD, stock EOD and stock trade-quote are bounded
    probes. The stock quote flat file is **gated** behind
    `--include-stock-quote-flat-file`, off by default, because even a probe
    could start the vendor's generation of a very large file. Coverage shows
    it as "not probed (gated)".
  - **Python:** `bench/p1/stock_index_rate_checks.py` runs the same
    requests through the Python package.
- **Endpoint coverage shows the subscription each wrapper requires.**
  - **The rule:** the tier the service named when refusing, or FREE where a
    FREE tier of that product was entitled. Anything else is unknown; it is
    never inferred from the family.
  - **Summary:** a table counts the wrappers per product and tier.
  - **Relabelled:** the options PRO columns are now "PRO account" (options
    PRO; stocks and indices FREE).
- **Full trade stream and contract discovery** (`praevis-thetadata-stream`).
  - **Trades:** `Kind::Trade` (contract plus exact trade fields, from the
    vendor's documented example), `subscribe_full_trades` /
    `unsubscribe_full_trades`, and a `trades` counter.
  - **`discover_contracts`** (manual, no login): writes the top 10, 100 and
    1,000 contracts by trade count in the latency harness's format, with
    the trade date in each header. This is the replay day on the dev feed.
- **W10 dev-feed latency recorded** (ADR-0018). The p99 ≤ 50 µs target:
  - **Met** at 100 and 1,000 contracts (38 and 35 µs, up to 25k quotes/s, 0
    dropped).
  - **Not reliably met at 10:** 50 and 57 µs, because a sleeping consumer
    pays a thread wake-up per quote, and Windows wake-ups are slow and
    variable.
  - **Not yet explained:** a max of about 4 ms on Windows, and 1.07 cores at
    25k quotes/s.
  - **Not yet run:** the live market.
- **Latency diagnostics** (W10).
  - **Harness:** reports the 20 slowest events with their times, to tell
    periodic stalls from random ones. A measurement-only `--consumer spin`
    option isolates the cost of waking a sleeping consumer.
  - **Stream:** `Stats::heartbeat_max_interval_ms` shows how far apart the
    Terminal spaces heartbeats under load.
- **Consumer wait strategy for the real-time stream: deferred, with a full
  write-up.** [docs/performance/consumer-wait-strategy.md](docs/performance/consumer-wait-strategy.md)
  records the problem (the consumer's wake-up dominates the tail at low
  quote rates), the options and their CPU costs, what spinning cannot fix,
  a proposed opt-in `WaitStrategy` API, the gates before shipping, and the
  user's 2026-11-07 decision to keep sleeping as the only behaviour. Linked
  from the ROADMAP and ADR-0018. It includes the Windows sleep-against-spin
  runs (one each): p99 7 µs spinning against 31-34 µs sleeping, for about
  half a core, with no better max.
- **W10 record updated.**
  - **Restart:** a Terminal restart restores its REST session after our
    login ended it (verified, 200 within 15 s).
  - **Dev feed:** replays 2025-04-28, and a full-trade-stream subscribe
    delivered its first event in 1.5 s.
- **W10 findings recorded** (ADR-0018).
  - **Session:** our historical login ends the Terminal's REST session
    (200 to 478), but its live stream survives (24,135 quotes, no drops).
  - **The `Internal` on a later gRPC request stays unexplained.** An idle
    connection is ruled out (`w10-idle-001`: all OK after up to 180 s idle).
  - **The 150 s wait for the first quote is pending** the `--no-login`
    probe.
- **Diagnostics for the login-conflict probe's two open findings**
  (`w10-conflict-001`).
  - **Stream parser:** decodes the Terminal's `REQ_RESPONSE`
    (`SUBSCRIBED`, `MAX_STREAMS_REACHED`, `INVALID_PERMS`, `ERROR`, and the
    request id), and keeps the type name of other messages.
  - **`login_conflict_probe --no-login`:** watches a subscription alone, and
    logs every non-quote message and the first quote, with times.
  - **`live_p0 idle-reconnect`:** sends the same request after growing idle
    gaps, through `query()` and the raw stub. The server's status text stays
    in the private report only.
- **W10 latency harness** (`praevis-thetadata-stream` example `latency`,
  manual, `live-tests`).
  - **What it does:** subscribes to quotes for a contract file and records
    added latency, from frame read to consumer, at p50, p90, p99, p99.9 and
    max in a preallocated histogram.
  - **Also records:** quotes per second, drops, heartbeat gaps,
    allocations per frame and process CPU.
  - **No login:** the Terminal holds the credentials.
- **Step G recorded: the three approved option flat files to Parquet.**
  - **Results:** open interest (2.0M rows, 1.7 s), EOD (2.0M rows, 3.9 s)
    and trade/quote (13.8M rows, 38.1 s, 297.8 MB of Parquet against the
    vendor's 1.2 GB CSV). Heap peaks were 14-33 MiB.
  - **The stream is data:** no manifest anywhere in the streams.
  - **Timeout:** the 300 s default suffices.
  - **Coverage table:** marks the files as fully decoded, with values
    compared on the first message only.
- **`praevis-thetadata-stream`** (W10, unreleased, `publish = false`).
  Real-time option quotes from the operator's Theta Terminal WebSocket.
  - **Delivery:** one reader thread, an allocation-free parser with exact
    decimal prices, and a bounded, preallocated queue. When the queue is
    full it drops the newest event and counts it, and never blocks the
    Terminal.
  - **Counters:** heartbeat gaps, unparsed frames and drops.
  - **Dependency:** `tungstenite` (no TLS), approved for the real-time path
    only. Auth and history users do not pull it.
  - **Tests:** a loopback WebSocket server, and a counting allocator
    showing parse plus queue hand-off allocate nothing.
  - **`login_conflict_probe`** (manual, `live-tests`): what our gRPC login
    does to the Terminal's stream and its REST session.
- **W10 design note** (ADR-0018). The real-time slice covers:
  - **Connection:** the operator's Terminal WebSocket only, through a new
    `praevis-thetadata-stream` crate (`tungstenite`, no TLS).
  - **Events:** fixed-size, parsed without allocation, with exact decimal
    prices, delivered through a bounded queue that drops and counts when the
    consumer is slow.
  - **Measurement:** latency from the frame read to the consumer at p50,
    p99 and p99.9.
  - **Probe:** the login-conflict probe.
  - **Order:** the dev server first, then scale, then the live market.
- **Option snapshots value-verified on identical bytes** (`opt-same-001`).
  - **Snapshots:** all 14 decode equal through the columnar and legacy
    decoders from one response. The earlier differences were the market
    moving between two requests.
  - **Flat files:** the first message of each of the three probed files
    (8,192 rows) decodes as ordinary tables, equal both ways.
  - **Coverage table:** records both, in two new check values.
- **Step G runner: option flat files to Parquet** (`live_job_memory
  --flat-file open-interest|eod|trade-quote --date <day>`, manual).
  - **What it does:** downloads one whole file through `job()` to private
    Parquet, deleted afterwards, measuring heap, RSS, rows, batch sizes and
    time.
  - **Timeout:** a longer request timeout, 1800 s by default.
  - **Refused:** the option quote file (about 38 GB). It is not an accepted
    value.
  - **AGENTS.md:** records the flat-file rule. Probes are bounded; full
    downloads of these three files are approved, and the quote file and all
    other flat files still need approval.
- **`live_p0 option-checks --same-response`.** Each request is sent once,
  and every message of that response is decoded by both the columnar decoder
  (the one `query()` uses) and the legacy decoder, then compared.
  - **Why:** separate live requests made the snapshot checks
    inconclusive, because the market moves in between.
  - **Flat files:** the first message only (at most 1 MiB), decoded both
    ways. This tests whether flat-file data decodes as ordinary tables before
    step G downloads any file.
- **Step F results recorded** (`opt-checks-001`).
  - **Values equal to the legacy decoder:** 34 option endpoints.
  - **Rows equal, values pending:** 13 snapshots. The two requests ran
    seconds apart in a moving market; a same-response replay is next.
  - **Python:** all 47 OK.
  - **Snapshots:** entitled during market hours.
  - **Flat files:** the three probed files stream data, not manifests.
  - **Coverage table:** gains a value-check column from a closed
    vocabulary.
- **Step F live checks for every option endpoint** (manual, never CI).
  - **`live_p0 option-checks`:** every option RPC through `query()`, with
    values compared against the legacy decoder. Snapshots use a current
    expiration. Flat files are bounded probes that record whether the reply
    is a manifest; the 38 GB option quote file is opt-in only.
  - **`bench/p1/option_checks.py`:** the same requests through the Python
    package.
  - **Shared requests:** the PRO map and the checks now use one request set,
    so they cannot drift apart.
- **W5 memory target recorded as met for the streaming path.** Over 7 live
  runs of up to 26.6M rows, `job()` to Parquet peaked at 103-182 MiB of Rust
  heap, with no growth with rows.
  - **Why it varies:** the spread comes from stalls (a slow request lets the
    bounded read-ahead fill).
  - **Not bounded:** Parquet footer metadata (about 13 KB per row group) and
    the Python process baseline.
  - The failed single-run prediction stays in the record as the reason for
    the repeats.
  - **AGENTS.md:** the memory rule gains one narrow, cited allowance for
    this path's Rust heap.
- **`live_job_memory`** (manual, never CI). It writes one live W5 job to
  Parquet under a counting allocator.
  - **What it records:** the Rust heap against rows written, the process
    peak working set or RSS, and batch sizes.
  - **What it is for:** finding why M5 (two days) used 204 MiB where 135
    were predicted, before any fix.
  - **Also added:** workload M4b, M4's other day. CI's clippy step builds
    the example on Windows too.
- **M5 and the job memory reproduction's controls.**
  - **M5:** M4 over two days. Same part sizes, twice the rows.
  - **`job_memory.rs`:** `JOB_MEMORY_STRIKES` sets the number of parts, and
    the output adds the process's peak RSS. Offline, quadrupling the parts
    at a fixed part size moves the peak only by Parquet's footer metadata.
  - The memory reruns are recorded in the plan. The target is not yet
    recorded as met.
- **`job()` per-strike split verified live** (`opt-split-003`). It returned
  the same 938,663 rows, exactly equal, in 7.4 s. That is 1.9× faster than
  before the read-ahead fix at a similar service speed, and 5.3-6.5× faster
  than the single all-strike request that day.
- **Memory-bound runner for W5** (`bench/p1/options_memory.py`, manual).
  - **What it does:** runs one job in one mode per process, either streamed
    to Parquet or held as a Polars frame, and records peak memory, rows and
    file size.
  - **Workloads:** M1-M3 are the W5b shape over 15, 60 and 120 minutes.
  - The private Parquet file is deleted after its size is recorded.
- **D2 interleaved repeat recorded.** Three cycles, each running the vendor,
  ours Python, Rust at 8 and Rust at 1 in that fixed order, give the same
  ratios as the sequential run. W5c at 8 is 9.4× (Python) and 8.4× (Rust)
  the synchronous vendor package, and 3.4× and 3.0× its threaded variant.
  The worst-case W5c pair is 7.1×. This resolves the drift caveat.
- **Per-strike split for all-strike fine option quotes** (`job()` and the
  Python methods with `plan`).
  - **What splits:** an `option_history_quote` for every strike at a `tick`
    or `1s` interval, with one concrete expiration and no `strike_range` or
    `max_dte`. When the scheduler runs at least 2 requests at once, the job
    lists the expiration's strikes (one extra request) and sends one request
    per strike, skipping strikes without data.
  - **Why:** the service waits about 60 s before answering such a request
    whole. Split 8 at a time, the same 938,663 rows came back exactly equal
    in 9.1 s instead of 58.9-69.6 s (`opt-split-001`).
  - **What stays whole:** `query()`, `plan=False` and every other shape.
  - **Order:** by date, then strike ascending.
  - **Probe:** `live_p0 split-probe` also runs `job()` and compares it
    exactly with the reference.
- **Options baselines D2 recorded**
  ([results](docs/performance/options-d2-results.md)).
  - **W5c (8-way):** 9.8× the synchronous vendor package (Python) and 11.0×
    (Rust); 3.3× and 3.7× its threaded variant.
  - **W4c and W6c:** 5.0-8.1× threaded and 9.3-10.5× synchronous.
  - **Why the vendor's threads gain little:** its client-side time does not
    overlap. This is consistent with work held under the GIL, but not
    profiled.
  - **Caveats:** sequential runs, one host, one date, and per-expiration
    workloads only. The memory bound is not yet assessed.
- **`live_p0 split-probe`** (manual, never CI). It tests splitting
  all-strike tick and 1 s quote requests per contract.
  - **Why:** the shape probes showed that those requests pay about 60 s
    before any data, while one contract over a whole day takes about 1 s.
  - **What it compares:** the all-strike request, run before and after, with
    the same request once per listed strike, at concurrency 1 and 8.
  - **What it reports:** wall times, rows, and whether the results are
    exactly equal, using an order-independent digest of the row values. Only
    the equality is reported.
- **Options baselines harness (D2)** (manual, never CI):
  - `options_vendor.py` (vendor package) and `bench/p1/options_ours.py`
    (this package): time whole workloads into Polars, synchronously and
    threaded at the same concurrency.
  - `live_p0 workload`: the same workloads through Rust `query()`, up to 8
    at a time.
  - **Workloads:** scaled 12-request W4c/W5c and 8-request W6c for fan-out,
    plus shape probes S1-S5 for the server-slow windowed quote requests.
  - **Correction:** "one row per message" holds for EOD only.
- **Like-for-like incremental memory.** Both clients ran only the public
  calls (`baseline.py --e2e-only` for the vendor).
  - W1 is 0.91×, and W2 is 0.53×, just over the 0.5 line. Total RSS is 0.98×
    and 0.88×.
  - These replace the earlier 0.88× / 0.33× and 0.78×, whose vendor runs also
    kept a raw drain in the same process.
  - Criterion d stays a recorded miss.
- **Options workloads W4-W6 and `live_p0 sizes`** (manual, never CI). First
  bounded definitions in `bench/python-baseline/workloads.json`: SPY on
  2024-06-14 at 1-minute and 1 s quotes, tick trades and quotes, and Greeks.
  `sizes` sends them one at a time and counts decoded rows and bytes per
  request. It drops a request once it passes `--max-rows` (default 1M, the
  vendor's sizing guide), so the volumes are measured before any baseline.
- **Incremental memory recorded** in the P1 exit record: peak minus the idle
  baseline after imports and login, beside the total.
  - W1 is 10.1 MiB for ours against 11.5 MiB for the vendor (0.88×).
  - W2 is 14.9 MiB against 44.5 MiB (0.33×).
  - The vendor harness also keeps its drained responses and converts them in
    the same process, so these ratios are not like-for-like.
  - `baseline.py --e2e-only` runs only the public calls, for a like-for-like
    rerun.
  - Criterion d stays a miss on total RSS.
- **`SessionEnded` error.** The service answers `UNAUTHENTICATED` when a
  later login for the account has ended the session. The session probe
  `opt-session-001` confirmed this on 2026-11-05: the first of two logins
  failed with that code.
  - Every query path now reports it as `QueryError::SessionEnded`: `query()`,
    `job()` and the stock EOD streams. Python raises `SessionEnded` (a
    `QueryFailed`): "session is no longer valid; another login may have ended
    it".
  - It is not retried, and the client never logs in again by itself.
  - EOD-L3-016 and its stock EOD matrix row are amended (Coordinator
    decision, 2026-11-05). Before, `UNAUTHENTICATED` stayed
    `Remote(Unauthenticated)` on the stock EOD streams. Only the variant
    changes; the behaviour is the same.
  - The P1 exit record, the ThetaDataDx review and the client docs now call
    the one-session rule confirmed.
- **Options PRO entitlement map recorded** (`opt-pro-entitlements-001`).
  - **Entitled:** 33 of 51 option RPCs, including every Greeks and
    trade-Greeks order. None is tier-denied.
  - **Uncertain:** the 14 snapshots (no data) and the 4 flat files
    (invalid argument).
  - **Coverage table:** gains an options PRO column beside FREE.
  - **Generator:** checks the PRO entries against the same closed
    vocabulary.
- **Tier-aware scheduler.** A new client sizes its scheduler from the
  account's tier in the login response: the highest of the stock, options
  and indices subscriptions, since the vendor sets concurrency account-wide.
  - FREE keeps the documented 1 concurrent request and 20 per minute.
  - VALUE, STANDARD and PRO get 2, 4 and 8 concurrent requests, with no
    per-minute limit (the vendor documents concurrency limits only).
  - Rust: `Tier`, `SchedulerPolicy::for_tier`, `ThetaClient::tier` and
    `scheduler_policy`; `with_scheduler` still overrides.
  - Python: `Client.tier` and `Client.scheduler`. Unset `concurrency` and
    `per_minute` come from the tier; `per_minute=0` removes the limit.
  - An unrecognised subscription value counts as FREE.
- **Options PRO live tooling** (manual, never CI):
  - `live_p0 entitlements --set options-pro --flat-file-date <day>`: every
    option RPC once, each read for a few messages. Flat files come last and
    read one message of at most 1 MiB: a larger one is refused from its
    length prefix before its body is read, so no bulk data is pulled.
  - `live_p0 session`: a second login, then one request on each session,
    recording both gRPC codes.
  - CLAUDE.md records the user's approval of the one PRO map run.
- **Dependency A/B benchmark mode.** `eod_benchmark compare
  --dependency-change`, and the `dependency_change` input of
  `eod-performance.yml`, compare two revisions whose only difference is
  `Cargo.lock`.
  - Every other provenance field must still match, and the flag with
    identical lockfiles is refused.
  - Reports and the summary are labelled "dependency A/B" with both lock
    hashes.
  - The 1.05/0.95 decode-p50 gate and the decision rules are unchanged
    (`benchmark-policy.md`, "Dependency A/B").
- **Options phase plan** ([plan](docs/architecture/options-phase.md)): the
  user's 2026-11-04 decisions (options PRO, P1 done, the incremental memory
  metric), the vendor facts re-verified for PRO, and the step order from
  measurement to optimization.
- **ThetaDataDx P1 phase-exit re-review**
  ([record](docs/research/thetadatadx-review.md)).
  - No changes since the reviewed revision, and every watch item is
    unchanged.
  - New watch item, market-data sessions: their README says separately
    logged-in market-data clients coexist. That conflicts with our P1
    observation, so the one-session explanation in the P1 exit record is
    marked unconfirmed.
  - Each improvement now has its P1 status.
- **P1 exit results** ([record](docs/performance/p1-exit-results.md)).
  - **a, met:** all 10 FREE-entitled endpoints, with values equal to the
    legacy decoder.
  - **b, met on medians, within the service's noise.**
  - **c, met for the Rust decoder** (15.9× / 10.4× less CPU than Python with
    Polars). Through the Python package into Polars it is 9.0× / 9.2×.
  - **d, not met:** peak memory is 0.97× / 0.79× the vendor's, with an
    incremental metric proposed for a separate decision.
  - **e, met.**
  - **Finding:** one active session per account.
- **P1 exit runners** (P1 PR 7, manual only; `bench/p1/`).
  - `live_p0 checks` runs the 10 FREE-entitled endpoints through `query()`.
    Each is compared value by value with the legacy decoder on a second
    request; the report holds statuses, counts and schemas, never values.
  - `live_checks.py` runs the same endpoints through the Python package's
    vendor-named methods.
  - `compare.py` measures W1 and W2 through the Python package like the vendor
    baseline: end to end with Polars and pandas, plus conversion only from the
    baseline's captures, through the new native `_decode_frames`.
  - Peak memory is recorded by both `compare.py` and, now, `baseline.py`.
    The Windows reading uses declared handle types.
  - The loopback benchmark gains a `transport-drain` engine and a per-engine
    `client_us_per_row` (wall time added on top of the transport).
  - **One session per account.** A second login ends the first session, so
    the Python `Client` gains the vendor's `existing_authorized_client` to
    share one. `QueryFailed` now carries the gRPC code name.
  - CI runs the runners' offline tests.
- **Python vendor-named methods and credentials** (P1 PR 6b).
  - All 81 vendor `ThetaClient` methods are generated with the vendor 1.0.17
    signatures (names, order and defaults), plus a keyword-only `plan`. Each
    forwards every argument to the same native query.
  - The client's `dataframe_type` (`"polars"`, the vendor default, `"pandas"`
    or `"arrow"`) picks the zero-copy conversion.
  - Tests check every signature against the pinned inventory, and that
    forwarding the vendor defaults builds the same wire query as omitting
    them. An alias adds about 0.6 µs per call (gate ≤ 5 µs).
  - `Client()` and `Client.from_env()` choose credentials in the ADR-0020
    order: explicit `creds_file`, `api_key`, or `email` and `password`; then
    `THETADATA_API_KEY`, the `THETADATA_EMAIL` / `THETADATA_PASSWORD` pair,
    `THETADATA_CREDENTIALS_FILE` and `./creds.txt`.
    - Credential files are parsed by the same Rust code as the CLI.
    - Blank values fall through, and error messages never include values.
- **Python package, native core** (P1 PR 6a). `crates/praevis-thetadata-py` is
  a pyo3 abi3 extension (CPython ≥ 3.10, D4), built with maturin as the
  `praevis-thetadata` wheel (D3). It is not published.
  - `Client(api_key)` / `Client.from_env()` runs every query in Rust (the
    scheduler, transport and Arrow decoding) with the GIL released.
  - `query(endpoint, **vendor_params)` reaches all 100 endpoints by vendor or
    RPC name, through generated, typed keyword-argument mapping. An explicit
    `None` clears an optional field, as in the vendor wrappers. Unknown or
    missing arguments are `TypeError`.
  - Results implement `__arrow_c_stream__`, and batches implement
    `__arrow_c_array__`, so pyarrow, Polars and pandas import them without
    copying. pandas columns stay Arrow-backed by default, keeping exact
    decimals without per-value objects.
  - `batches(...)` streams batches as they arrive; `to_parquet(...)` writes
    from Rust; `describe(...)` shows the wire query without sending it.
  - The D.2 gates are tests. Python allocations do not grow with rows: Arrow
    stays at 4 blocks from 1M to 10M rows, and Polars grows only per batch
    (449 to 887). The Python layer adds about 0.3 µs per call.
  - CI builds the wheel on Linux and Windows and runs its offline tests with
    hash-pinned pyarrow, Polars and pandas. Nothing is uploaded.
  - New dependency: `pyo3` 0.30 (approved with arrow-rs and parquet), with
    arrow-rs's `ffi` feature.
- **Parquet output** (P1 PR 5).
  - `QueryStream::to_parquet` and `JobStream::to_parquet` (client feature
    `parquet`, on by default) stream batches into one file, through
    `praevis_thetadata_arrow::ParquetSink`.
  - The file is written as `<name>.partial` and renamed into place only when
    the whole stream is written. A failed or dropped query leaves nothing at
    the target, and an existing file is not replaced unless `overwrite` is set.
  - ZSTD level 1 by default (or uncompressed), in row groups of up to 131,072
    rows. The exact types round-trip: `Decimal128(38, 10)`, millisecond
    timestamps with their zone, `Utf8`, `Int64` and `Boolean`.
  - Columns still `Null` are held back until typed, up to 64 MiB, so the file
    gets the final types. A column written as `Null` that is typed later is a
    `Schema` error.
  - Writing runs on the blocking pool. It adds about 0.4-0.6 µs/row on the
    loopback benchmark (aarch64).
  - New dependency: `parquet` 60.1, with only its `arrow` and `zstd` features
    (arrow-rs, approved with arrow and pyo3). It adds 8 crates.
- **Planner and scheduler** (P1 PR 4b).
  - `SchedulerPolicy`, set with `ThetaClient::with_scheduler` and shared by
    clones of the client, admits every `query()` request.
    - The default is FREE's documented limits: 1 concurrent request and 20
      per minute (D5). `SchedulerPolicy::free_observed()` (3 concurrent,
      40/min) is an explicit opt-in.
    - A request holds its slot until its stream ends, fails or is cancelled.
    - Only `RESOURCE_EXHAUSTED` and `UNAVAILABLE` are retried, at open,
      before any row is delivered. Retries use jittered exponential backoff,
      and each one counts against the per-minute limit.
  - `ThetaClient::job(&request)` plans a request by date: EOD and at-time
    requests split at 366 days, intraday history per day. A request that sets
    `date` is not split.
    - Each part is a scheduled `query()`, with at most the concurrency limit
      in flight, merged in date order into one Arrow stream.
    - Parts with no data are skipped; an all-empty job is `NoData`. Other
      errors end the job after the rows before them.
    - Dropping or cancelling a job cancels its queued and running requests.
    - Columns keep the earlier part's type when a later part has no value.
  - Generated endpoints declare their `Split` rule and date-range accessors.
  - The typed stock EOD stream is not scheduled yet; it keeps its own stream
    admission until it becomes a wrapper over `query()`.
- **Generic query streams** (P1 PR 4a): `ThetaClient::query(&request)` streams
  any of the 100 generated typed requests as exact Arrow `RecordBatch`es.
  - Batching (`BatchPolicy`): the first rows are emitted as soon as they arrive.
    After that, a batch closes at 65,536 rows, 8 MiB, or 50 ms after its
    oldest row.
  - Frames are decoded in place from the bytes the framing assembled, with no
    `ResponseData` or payload copy (option 2a, absorbed). Frames up to 64 KiB
    are decoded inline; larger ones go to the blocking pool.
  - The stock EOD stream's deadline, idle timeout, admission, cancellation and
    partial-result rules apply. Rows decoded before an error are delivered
    first, and the error is returned once.
  - A column's Arrow type is fixed by its first value; text stays `Utf8`. The
    only schema change between batches is a `Null` column becoming typed.
    `collect()` / `unify` gives earlier batches the final type.
  - Loopback end to end (aarch64): 5.9 / 6.1 µs/row against 17.2 / 18.1 for
    the typed stock EOD stream, with the first batch no later
    ([results](docs/performance/p1-columnar-results.md)).
  - `EodError` is now `QueryError`, with `EodError` kept as an alias. Its
    messages no longer say "stock EOD".
  - Generated endpoints gain `PATH`, `Request` and `request()`.
  - The client now depends on `praevis-thetadata-arrow`. The packaging
    rehearsal stages it in its own wave, and it stays `publish = false` until
    the next approved release.
- **P1 criterion c met for decoding.** Replaying the real P0 captures on the
  maintainer's Ryzen, the Arrow decoder uses 3.46 µs/row (W1) and 6.07 µs/row
  (W2): 15.9× and 10.4× less CPU than the vendor Python package with Polars
  ([results](docs/performance/p1-columnar-results.md)).
  - `columnar_benchmark --replay <dir>` times the decoders on private captures,
    printing no values.
  - Synthetic frames now declare their content size, as the vendor's do.
    `--frames streaming` keeps the 2 MiB-window case. That case had inflated
    the older decoders on Windows to about 50 µs/row, because they create a
    ZSTD context per message.
  - Timing no longer counts allocations or holds every sample's inputs at
    once.
- **Columnar Arrow decoder** (P1 PR 3), in the new `praevis-thetadata-arrow`
  crate. It is not published yet and has no client API yet.
  - `ColumnarDecoder` turns `ResponseData` messages into exact, coalesced
    Arrow batches:
    - prices as `Decimal128(38, 10)`;
    - timestamps as `Timestamp(Millisecond, America/New_York | UTC)`;
    - `Utf8`, `Int64` and `Boolean`.
  - A column's type is fixed by its first value. Mixed kinds or zones in one
    column are an error, never a coercion.
  - Headers are compared in place, and the ZSTD context and buffer are
    reused, so a warm decoder makes no allocation per message.
  - Per-message limits match the bounded decoder's. A failed message keeps
    the rows before it.
  - The client's adversarial corpus adds a fifth oracle. Arrow values equal
    the legacy decoder's on every input both accept (11,902 in the short run).
    Rejections match the bounded decoder's class.
  - New `columnar_benchmark` on synthetic vendor-shaped workloads (aarch64
    sandbox): 3.08 / 3.45 µs/row against 4.76 / 5.47 for the bounded decoder
    ([results](docs/performance/p1-columnar-results.md)).
  - New dependencies: `arrow-array` and `arrow-schema` 60.1 (arrow-rs,
    approved with parquet and pyo3).
- **FREE entitlement map results** (run `p1-entitlements-001`, PROD, 2026-11-04,
  36 requests, no stop), in `docs/endpoints/status.json` and the coverage table:
  - **10 entitled:** stock, option and index EOD; stock, option and index
    symbol lists; stock dates; option expirations and strikes; interest-rate
    EOD.
  - **24 tier-denied** (`PERMISSION_DENIED`): VALUE required for 14, STANDARD
    for 8, and no tier named for 2 (stock flat-file EOD, option trade Greeks
    first order).
  - **2 `NOT_FOUND`** (futures symbol list, corporate-action splits), recorded
    as no-data and marked uncertain: they may mean "not served" or "not
    entitled".
  - The 64 RPCs that were not probed are shown as "not probed", never inferred
    from their family. Committed results hold classifications and gRPC codes
    only.
- **FREE entitlement map probe** (P1 PR 2): `live_p0 entitlements` sends 36
  single requests through the generated typed requests, one per endpoint
  family, strictly sequential and 3.5 s apart. It reads at most 5 messages and
  then drops the stream. It records status, status text, timings, message
  counts and bytes, never row values. Per-endpoint refusals are recorded and
  the run continues; `RESOURCE_EXHAUSTED` or `UNAVAILABLE` ends it. CI now runs
  the live runner's offline loopback tests.
  - It is a one-time, user-approved exception to "never sweep endpoints"
    (`CLAUDE.md`). Re-running it, for example after a tier upgrade, needs
    approval again.
  - Vendor error text stays in the private, ignored report. Committed results
    in `docs/endpoints/status.json` are a classification (entitled,
    tier-denied, invalid-argument, no-data, other) plus the gRPC code. The
    generator rejects any other field or value.
- **Typed requests for all 100 RPCs**, generated from the pinned vendor 1.0.17
  inventory by `tools/generate_endpoints.py` (P1 PR 1). Module
  `praevis_thetadata_client::endpoints`:
  - 81 requests mirror the vendor wrappers exactly: their defaults, date and
    time formatting, contract specs, and truthiness guards. An explicit
    `false`, `0` or `""` is not sent, as in Python.
  - The 19 descriptor-only RPCs (futures, corporate actions) are generated
    from their request messages and marked unstable.
  - `ThetaClient::stream_raw` dispatches any of them and returns the raw
    response stream.

  A generated coverage table (`docs/endpoints/coverage.md`) replaces
  per-clause matrices; CI fails if the generated files are stale.
- The P1 design, **approved 2026-11-04** with every recommendation ([docs/architecture/p1-design.md](docs/architecture/p1-design.md)):
  - generated typed requests for all RPCs;
  - an exact Arrow columnar decoder (Decimal128(38,10), millisecond
    timestamps proposed);
  - message coalescing and inline decoding;
  - a planner and scheduler;
  - a Parquet sink;
  - the Python pass-through package;
  - a PR sequence and decisions. Docs only.
- ThetaDataDx monitoring: a watch-item list, re-reviewed at each phase exit.
- P0 measurement results
  ([docs/performance/p0-results.md](docs/performance/p0-results.md)):
  - one row per gRPC message;
  - the vendor's network and server time dominates, varying up to 14×;
  - our decoders use 5-7× less CPU per row than the vendor Python package
    today, against a floor of about 2.5 µs/row set by libzstd for one ZSTD
    frame per row;
  - the first row arrives 7-40× sooner;
  - FREE served ≥ 3 concurrent requests with no per-minute limit at 40/min;
  - the EOD date span is capped at 366-730 days.
- The performance architecture plan is **approved** (2026-11-03). Recorded:
  - the user's decisions;
  - a thin pass-through Python design over Arrow C Stream data, with
    zero-cost vendor-name aliases and benchmark gates;
  - the Terminal-only real-time path;
  - the ThetaDataDx review (license and vendor terms).

  CLAUDE.md gains the scoped vendor-package benchmark exception and the
  lighter process; ADR-0007 is superseded.
- A proposed performance architecture plan
  ([docs/architecture/performance-plan.md](docs/architecture/performance-plan.md)).
  It covers:
  - researched vendor tier facts;
  - a workload catalogue with baseline-relative targets;
  - a scoped proposal to benchmark against the vendor Python package;
  - a target design: generated endpoints, Arrow, scheduler, PyO3, real-time;
  - a roadmap tied to subscription upgrades, and a lighter process.

  Planning only; no code changes.
- Publication record for `0.1.0-alpha.2`: registry checksums, the tag, the
  offline replay on the release commit, and Windows/Linux crates.io installs
  and consumers ([record](docs/crates-io-release-plan.md#publication-record-010-alpha2)).
- Paused-clock EOD lifecycle tests through an internal transport seam
  (EOD-L3-019, deferred item 4). They pin exact idle and deadline boundaries,
  simultaneous expiry, idle reset per message, empty trickles, consumer
  pauses, admission waits, offloaded decoding and cancellation. Neutral on
  the decode benchmark gate ([results](docs/performance/eod-clock-seam-results.md)).
- Trusted-TLS success tests for the typed and raw EOD APIs (EOD-L3-005,
  deferred item 3). Each test generates its own CA and server certificate with
  `rcgen`, a new dev-dependency using the ring backend (decision D-F b), so no
  private key is committed. An untrusted issuer and a wrong server name are
  rejected before any request. Normal builds are unchanged: no `rcgen`,
  OpenSSL or aws-lc.
- An adversarial decoder corpus (EOD-L3-021, deferred item 2, D-G). It runs
  exhaustive byte edits, structural, envelope and ZSTD framing catalogues, and
  seeded mutations through the envelope parser, both bounded modes and the
  legacy decoder, checked against prost and the legacy decoder as oracles.
  The short run is in CI; a 2,000,000-case long run is manual.
- A process-memory profile of the typed EOD client (EOD-L3-023, deferred
  item 1, D-H), with no new dependency: the `eod_memory` example and a
  `memory` option on the performance workflow. libzstd fits the accounted
  budget. Transport buffering adds about one encoded message per open stream
  and is bounded linearly by `concurrent_streams`; it is outside the shared
  budget, so total memory is still not claimed bounded
  ([record](docs/performance/eod-memory-profile.md); proposed item 8).
- Root-cause investigation of EOD transport buffering (proposed item 8),
  documentation and experiment harness only. Call-site attribution proves that
  tonic 0.14 keeps one exact-size decode buffer per open stream
  (`codec/decode.rs:199`) until the stream ends, independent of HTTP/2
  windows and message limits. Four alternatives were prototyped on unmerged
  branches and measured; own message framing would cut 16-stream peak heap
  from about 505 to 128 MiB
  ([record](docs/performance/eod-transport-buffering.md)). No data-path change.

### Fixed

- An abandoned offloaded decode job now releases its schema lease before its
  job permit, using a declaration-ordered `JobLeases`. A newly admitted job can
  no longer observe the previous job's schema lease, and the cancellation test
  asserts this without a wait (deferred item 7). Neutral on the decode
  benchmark gate ([results](docs/performance/eod-lease-order-results.md)).

### Changed

- The maintainer desktop's benchmark tolerances are now 1.05/0.95, the same
  as the runners, after a three-round A/A showed no every-round shift above
  0.3% (deferred item 6, [record](docs/performance/eod-desktop-aa-results.md)).
- `tools/check_repository.py` also verifies every local Markdown `#anchor`
  link (#39).

## [0.1.0-alpha.2] - 2026-11-03

### Changed

- **Client endpoint URLs with credentials, a query or a fragment are now
  rejected** (`Error::Config` / `EodError::Configuration`) before tonic parses
  them, matching the auth URL rule. No error, `Debug` or log output can echo
  such a URL (EOD-L3-017).

- **Timestamps after 9999-12-31T23:59:59.999Z are now rejected** in both the
  Table formatter and the numeric `Timestamp`. They previously formatted as
  `+10000-...`, which is not RFC 3339 (EOD-L3-009). A platform-independent
  boundary catalogue covers epoch, the New York DST edges and the limits.
- The client README and crate description no longer imply that total memory
  is bounded. Only the client's own accounted allocations are, until
  transport and ZSTD C-allocator profiling exists (a 0.1.0 exit gate, D-C).
- `Price` documents representational equality and per-value scale.

- **EOD benchmark policy and resource calibration** (PERF-L3-008,
  EOD-L3-023):
  - Decode p50 on the eight 10,000-row workloads gates performance
    acceptance, with tolerances approved on 2026-11-02: runners 1.05/0.95;
    the maintainer desktop 1.10/0.90 (provisional).
  - The harness gains `--extremes`, limit-sized text and header batches, and
    the workflow passes `run_args`.
  - The resource defaults are kept, with their effective ceilings documented:
    the 128 MiB accounted budget binds before the other limits combine.
    Limit-sized batches complete at the 16-stream cap on Windows and Linux.

- **Faster bounded EOD decoding.** Each cell is read by a hand-written
  decoder with prost-identical semantics, plus fast paths for two-byte
  null/boolean/small-integer cells, instead of building a prost `DataValue`.
  On the Windows and Linux x86 runners, decode is faster by 21-36% for nulls,
  8-16% for mixed and 6-12% for prices, against `main`. This recovers the
  recorded null/price regression; preflight, limits and errors are unchanged
  ([results](docs/performance/eod-decoder-results.md)).

### Added

- **alpha.2 readiness record** (2026-11-02):
  - All five `0.1.0-alpha.2` exit gates are met.
  - Every EOD L3 clause has a disposition: 24 closed, 5 closed with a named
    deferral, 1 not applicable, 0 open.
  - releases.md lists the release procedure awaiting approval and a beta.1
    API-freeze checklist, which includes the `Price` comparison helper.
  - Not released: the version stays `0.1.0-alpha.1`.

- **Observed PROD service semantics for stock EOD (EOD-L3-029)**, from seven
  authorized FREE-account captures on 2026-11-02. Numeric, Table and raw
  replay agree value-for-value on every data run. Observed (not guaranteed):
  - both date endpoints are inclusive; rows ascend, one per frame;
  - non-trading days are omitted;
  - weekend, holiday and unknown-symbol queries all return `NOT_FOUND`
    before data;
  - FREE history excludes August 2020;
  - history is not split-adjusted;
  - price scale varies per value.

  Open questions stay listed as unresolved in the
  [semantics table](docs/requirements/stock-eod-evidence.md#observed-service-semantics-eod-l3-029).

- A dependency-log capture test (`tests/eod_logs.rs`) shows that TRACE-level
  `tracing`/`log` output from hyper, h2, tonic and reqwest never contains the
  API key, session token, account email or remote payload/status text
  (EOD-L3-017). It adds `tracing` and `log` as dev-dependencies (D-D(a));
  both were already in the dependency graph.
- releases.md lists every item deferred from alpha.2 in one block, and
  proposes a `0.1.0-alpha.3` hardening milestone for them. Item 7 makes an
  abandoned worker release its schema lease before its job permit, the root
  cause of the CI race fixed in the test by #34.

- An EOD contract test with an injected auth-connection counter shows that
  typed queries never re-authenticate (EOD-L3-005). Typed errors are checked
  for the absence of the session token and account email.

- EOD acceptance tests:
  - per-value price scales across rows and batches;
  - `grpc-timeout` metadata capture;
  - a bounded adversarial decoder corpus (40,000 classified envelopes);
  - a runnable partial-failure consumer example (`eod_partial`).

- The **Synthetic EOD performance** workflow gains a before/after mode on
  Windows and Linux runners: clean worktree builds, alternating AB/BA rounds,
  native comparisons, raw reports, and a ratio summary
  (`tools/eod_compare_summary.py`). Use baseline = candidate for A/A noise.

- Publication record for `0.1.0-alpha.1`:
  - crates.io URLs and registry checksums, tag and commit;
  - Windows and Linux installs from crates.io;
  - Linux consumers built from crates.io only, with no native-store packages in
    the default auth/client trees, and the published CLI's lifecycle;
  - docs.rs status: four libraries built (auth with `native-store`), and the
    CLI is binary-only;
  - single-owner status, with a backup-owner recommendation.
- releases.md and ROADMAP mark alpha.1 as released and alpha.2 as the next
  target.
### Fixed

- The CLI package description and the README package table no longer imply
  that saving is automatic. Saving is opt-in with `auth --save`; the published
  alpha.1 description is corrected for the next release.

## [0.1.0-alpha.1] - 2026-11-02

First experimental prerelease on crates.io: `praevis-thetadata-auth`,
`-core`, `-proto`, `-client` and `-cli` (tag `v0.1.0-alpha.1`, commit
`0d3ea72`). It is independent and unofficial, APIs may change between alphas,
and it is not full Python parity. The Python compatibility baseline is 1.0.17.

### Changed

- **Publishing enabled for the experimental `0.1.0-alpha.1` prerelease**
  (`publish = ["crates-io"]`). Publication itself is manual and approved by
  the owner, in wave order (auth, core, proto, then client and CLI); no
  workflow publishes. The READMEs now describe crates.io installs with
  explicit prerelease versions and experimental wording.

- **Packaging (alpha.1, part B):**
  - The client archive is self-contained: its build script takes the
    descriptor from the proto crate (a build dependency) instead of a sibling
    path, and the checkout-only examples (EOD benchmark, `live_eod` runner)
    are excluded from the archive.
  - `tools/staging_registry.py` rehearses publication in a local `file://`
    registry: wave 1, then client and CLI resolved from it. It builds
    consumers outside the workspace, installs the CLI, and checks file lists,
    hashes, license files and forbidden inputs. A new "Packaging rehearsal" CI
    job runs it on Ubuntu and Windows.
  - Default auth and client consumers are checked to resolve no native-store
    packages. Nothing is published; `publish = false` is unchanged.

- **Packaging (alpha.1, part A):**
  - All five packages are now `0.1.0-alpha.1`, versioned together and
    independently of the Python baseline. Internal dependencies require exactly
    `=0.1.0-alpha.1`.
  - `rust-version` is 1.88, verified against the locked dependency graph.
  - Each package has public metadata and a README with supported platforms and
    an independent/experimental/no-full-parity note. Library READMEs double as
    crate documentation, and their examples run as doctests.
  - Every package archive includes `LICENSE` and `NOTICE` (proto also
    `LICENSE.upstream`), and copy drift is checked. NOTICE records the 1.0.17
    provenance.
  - `publish = false` is unchanged. No package was published.

- **CLI: Python-order credentials, and saving only with `auth --save`**
  ([ADR-0020](docs/adr/0020-in-memory-sessions-and-optional-persistence.md);
  AUTH-L3-025/026 replace the retired AUTH-L3-001/010).
  - Credential order is now `--creds-file`, `THETADATA_API_KEY`, a complete
    `THETADATA_EMAIL`/`THETADATA_PASSWORD` pair, then `THETADATA_CREDENTIALS_FILE`
    or `./creds.txt`, matching the vendor package. `THETADATA_CREDENTIALS_FILE`
    is no longer the highest precedence.
  - An incomplete or blank email/password pair falls through instead of
    failing. A selected file that fails still errors.
  - `praevis-thetadata auth` now logs in and reports the account **without
    saving**; `auth --save` saves as before. `--save` with `status` or
    `logout` is an argument error (exit 2).
  - Status, logout, the storage identity and the v1 record are unchanged, so
    records saved by earlier versions keep working. A failed login still
    leaves an existing record intact.
  - **Migration:** scripts that relied on `auth` saving must add `--save`, and
    scripts that relied on `THETADATA_CREDENTIALS_FILE` overriding
    `THETADATA_API_KEY` must unset the key or pass `--creds-file`. The
    benchmark tools pass `--save`; the before/after comparator detects
    whether each binary supports it.

- **Auth library: sessions are in memory by default; native persistence is
  optional** ([ADR-0020](docs/adr/0020-in-memory-sessions-and-optional-persistence.md),
  superseding ADR-0003). `SessionStore`, `StoredSession` and `StoreError`, and
  the `keyring` dependencies behind them, now require the `native-store` Cargo
  feature, which is off by default. A default auth build, and therefore the
  market-data client, no longer pulls in keyring, D-Bus or Windows credential
  packages for any target. With the feature enabled, the storage identity and
  v1 record are unchanged, so existing saved sessions keep loading. The CLI
  enables the feature, and its behavior is unchanged in this step. **Migration
  for library users of `SessionStore`:** add `features = ["native-store"]`. CI
  now tests auth with the feature off and on and checks the auth and client
  dependency trees.

- Documentation for the 1.0.17 baseline. The Python performance comparator is
  pinned to 1.0.17 (D4); its EOD wrapper and conversion code are unchanged
  from 1.0.12. The release plan records that the baseline update landed before
  alpha.1 (D5) and that the proto now has 100 RPCs. The ROADMAP lists the
  remaining follow-ups: futures research, explicit presence for the new
  optional fields, ADR-0019 supersession, and a possible ~1–2% Table-decode
  shift on mixed uncompressed fixtures that has not been measured on Windows.
  CLAUDE.md, the crates.io plan and the subscription matrix are updated, and
  the subscription matrix notes the documented service-side changes.

- **Timestamps with sub-millisecond or unknown precision are now rejected
  instead of silently truncated** ([ADR-0019](docs/adr/0019-timestamp-precision.md),
  EOD-L3-030). Python 1.0.16 added `ZonedDateTime.nanos`/`precision` with
  undefined semantics. Typed EOD streams end with `EodError::Unsupported`;
  batches already delivered stay partial. The raw table helper returns
  `DataError::TimestampPrecision`. Millisecond values, which is every
  response observed so far, are unchanged. The new core helpers are
  `check_timestamp_precision` and `timestamp_with_precision`; the existing
  `timestamp()` and `Timestamp::from_wire()` are unchanged.

- **Python compatibility baseline 1.0.12 → 1.0.17.** The descriptor
  (`35572458…5a58`) and manifest were regenerated from the hash-verified
  1.0.17 wheel. `praevis-thetadata-proto` now binds 100 RPCs instead of 82
  (17 futures RPCs and `GetStockFlatFileQuote` were added) and 212 messages.
  **Source-breaking for raw proto struct literals:** `Endpoints::ZonedDateTime`
  gained `nanos` and `precision`, so construct it with `..Default::default()`.
  Runtime decoding is unchanged: both decoders still ignore those fields,
  pending the ADR-0019 policy. The 1.0.17 inventory, catalogue and dispositions
  ledger are now the checked baseline, and the 1.0.12 set stays frozen. Futures
  RPCs and the new `stock_flat_file_quote` are `unresolved`, like the other
  flat files. The upstream monitor reports tracked = latest, 1.0.17.
  Auth requests, credentials and persisted sessions are unchanged.

- Research tooling is now version-agnostic. `research_python.py` takes its
  paths from the manifest `source_version`. It checks the frozen 1.0.12
  evidence alongside any newer baseline, and it fails if upstream removes,
  renumbers or retypes anything the frozen evidence recorded. One static
  inventory builder is now shared with `upstream_delta.py`, and it still
  regenerates the frozen 1.0.12 inventory byte-for-byte.
  `extract_protocol.py` reads a hash-verified wheel directly and takes the
  version from its METADATA. Futures RPCs get their own feature key.
  The baseline is still 1.0.12.

### Added

- **Alpha.1 PROD exit gate recorded (2026-11-01, Windows, FREE account):**
  - CLI auth lifecycle: `auth` stores nothing, `--save` persists the unchanged
    v1 record, then status/logout.
  - AAPL EOD capture `prod-aapl-alpha1-002` on the 1.0.17 baseline: one
    232-byte ZSTD frame. Numeric, Table and raw replay match each other and
    the 2026-10-04 capture's exact-value digest, and the real timestamps pass
    the ADR-0019 precision check.
  - FREE quote denial reproduced (code 7 at headers).
  - All five crates.io names returned 404 (not reserved).
- CI compile-checks the feature-gated `live_eod` runner with clippy, so a
  baseline bump cannot silently break it again (it broke after #17 and was
  fixed in #24). CI still never runs live checks.

- Constructed sixteen-column stock EOD regression coverage informed by the
  reviewed live schema, with invented values and independent exact-value checks
  across raw/numeric/Table interfaces and NONE/ZSTD. Added a revision-pinned
  ThetaDataDx watchlist and independent project naming brief. The CLI now has
  package-specific metadata and README; publication awaits name selection and
  the remaining archive/consumer checks.

- Connection inventory and editable SVG distinguishing direct HTTPS/gRPC from
  proposed Theta Terminal v3 REST/WebSocket adapters, with ADR-0018 and explicit
  enhancement requirements. Added a per-product/subscription manual test matrix
  and a bounded stock quote probe that passes only on the expected pre-data
  permission denial; other errors or unexpected data fail the assertion.
  A manual PROD AAPL probe reproduced the FREE account's gRPC code 7 at headers
  with zero batches. Paid-tier and Terminal verification remain untested.

- Explicit `--api-key-env` support for the manual live runner, reading only
  process `THETADATA_API_KEY` without requiring a file or exposing its value.
  The first authorized PROD AAPL single-day EOD check passed: live numeric/Table
  results and Windows/Linux offline raw/numeric/Table replay matched the private
  captured response. Broader service and performance acceptance remain open.

- Concrete versioned release milestones and exit gates, plus an optional
  feature-gated Rust live EOD capture/replay runner. Manual account checks use
  explicit credential files and retain private response/provenance artifacts;
  offline replay compares raw, numeric and Table interfaces. CI workflows stay
  unchanged and credential-free. Live observations are recorded separately.

- Typed EOD local frame/ZSTD resource-error provenance and a per-requirement
  acceptance matrix covering both numeric and Table APIs. Larger mock workloads
  exposed an existing HTTP/2 progress failure; finite query admission and a
  dedicated typed channel with fixed receive credit prevent paused streams from
  starving active decoding. Repeated Windows/Linux slow-consumer measurements,
  failed-calibration evidence and measured decode regressions are retained.
  Full EOD/performance acceptance remains open.
- Typed EOD resource-audit fixes: bounded outer-envelope decoding, conservative
  String capacity accounting, separate schema/batch reservations, deterministic
  running-worker cancellation tests, and opt-in bounded inline scheduling for
  small uncompressed responses. Repeated Windows/Linux measurements retain
  bounded offload as the portable default because Windows gains were mixed;
  Linux small numeric delivery improved by 51-65% in this fixture. Full stock
  EOD acceptance remains separate.
- Experimental typed stock EOD numeric batches with flat cell storage, lazy
  timestamp presentation, a shared Table adapter, preflight allocation/count
  bounds, finite decode admission, schema continuity and terminal stream errors.
  Added synthetic contract tests and a common legacy/Table/numeric benchmark;
  full EOD acceptance and live-service verification remain open.
- crates.io prerelease plan covering the five existing packages, name checks,
  credential-verification limits, packaging, ownership and release approval.
- Credential-free Rust EOD HTTP/gRPC fixtures with deterministic NONE/ZSTD
  batches and exact-value, wire-request, empty/partial/error and timeout tests.
  Tests exercise the current raw client; they do not claim typed EOD acceptance
  or vendor-service validation.
- Rust-native release decoder/delivery benchmark with raw latency/throughput
  samples, a separate allocation/peak requested Rust heap probe, executor-delay
  observations, embedded source/compiler and executable hashes, and guarded
  report comparisons. Added Windows/Linux CI smoke checks and a manual artifact
  workflow. Production decoding remains unchanged for the before baseline.
- Repeated Windows/WSL decoder baseline results with retained raw-report/binary
  hashes, explicit measurement boundaries and variability. Corrected mock TCP
  coalescing before retaining small-message delivery results; no production
  decoder optimization or live-service performance claim is made.
- Architecture review against Fowler separation, ports/adapters and applicable
  Twelve-Factor principles. Proposed ADRs 0013-0016 and 36 ARCH/PERF/EXT
  requirements define optional persistence boundaries, numeric batch delivery
  with explicit Table conversion, measured performance acceptance, protected
  enhancements, and optional local filtering/projection. Runtime changes remain
  planned; future PyO3 bindings are recorded on the roadmap.
- Exhaustive origin classification for requirements and ADRs, with mutation
  checks and an upstream-update impact template separating compatibility from
  protected Rust behavior. Classification is independent of acceptance status.
- Defined stock EOD requirements: six L1 outcomes, twelve L2 system contracts,
  and twenty-nine L3 acceptance contracts with owners, source/ADR links,
  intentional Python deviations, Rust-native fixture/benchmark obligations,
  and explicit measurement/vendor-evidence gates. Runtime acceptance remains
  planned. Added a selected-slice disposition while retaining all 531 source items.
- Requirement audit coverage for new namespaces, duplicate definitions,
  undefined references, and immediate-level parents, with mutation tests.
- Proposed ADRs 0007-0012 for a first stock EOD library slice, typed request
  presence/validation, exact values and batch schemas, stream lifecycle and
  resource limits, Rust-native protocol verification, and hybrid requirements
  traceability. Linked feature dispositions to the proposed decisions without
  marking unimplemented market-data behavior supported.
- Exact PyPI wheel recovery instructions and hash verification for optional
  research regeneration after removing the untracked local ZIP/extraction.
- Complete Python 1.0.12 source analysis and generated Markdown catalogue:
  14 artifact members, 9 modules, 251 functions/methods, 80 query wrappers,
  82 RPCs, 176 messages, 778 fields, and two enums. Added 531 inventory rows
  and 26 feature dispositions tracing research to existing auth evidence and
  future requirements, with explicit unresolved contracts.
- Reproducible archive-to-inventory checks, offline CI coverage checks, and
  omission/mutation tests. Preserve the original research and inventory by
  hash; document undeclared dotenv, conflicting gRPC version minimums,
  optional-field/default differences, conversion edge cases, and the two
  descriptor-only corporate-action RPCs without claiming live-service parity.
- Rust workspace with an independent `praevis-thetadata-auth` library and `theta`
  authentication CLI. Supports API-key and email/password authentication,
  explicit credential discovery, PROD/STAGE environments, and named profiles.
- Native session persistence through Windows Credential Manager and Linux
  Secret Service, with auth/status/logout commands usable across processes.
  Status reports locally stored metadata with server validity `not_checked`;
  logout removes only the selected local record.
- Market-data foundations: checked-in protobuf descriptor and generated gRPC
  bindings for 82 RPCs, transport-independent data types, and a client for
  requests, ZSTD decoding, and batch streaming. These foundations do not claim
  complete Python parity or verified live-service behavior.
- Authentication L1/L2/L3 requirements and six ADRs covering library boundaries,
  wire/credential contracts, native persistence, explicit session lifecycle,
  verification/provenance, and CLI runtime ownership. Documented the hybrid
  requirements organization in [the documentation index](docs/README.md).
- Python 1.0.12 artifact research, source hashes, and an API inventory. Recorded
  the publishing repository and commit from PyPI attestations, public GitHub
  access limitations, and matching wheel/sdist Python sources in
  [the upstream source investigation](docs/research/upstream-source.md).
- Windows/Ubuntu CI for formatting, Clippy, workspace tests, repository and
  documentation auditing, Python tooling tests, and synthetic native-store
  persistence tests. No live ThetaData credentials are required.
- Scheduled and manually triggered [PyPI compatibility monitoring](docs/upstream-monitor.md).
  It reads the tracked version from the protocol manifest, compares stable
  non-yanked releases with PEP 440, and fails on a newer version or an inability
  to verify. It does not automatically update the compatibility baseline.
- Synthetic auth benchmarks and before/after CLI startup comparisons with
  release-build provenance, executable hashes, alternating sample order, raw
  samples, percentile summaries, isolated native-store fixtures, and Windows/
  Ubuntu workflow support. WSL comparisons can stage identical binaries onto
  the native temporary filesystem.
- Forward-looking roadmap preserving the original performance review and table
  verbatim, with planned compatibility research and native Rust tooling work.
- Shared coding-agent guidance in [AGENTS.md](AGENTS.md) and
  [CLAUDE.md](CLAUDE.md), including project-specific Git conventions, and this
  changelog separating implemented changes from future work.

### Changed

- Renamed the project/repository to `praevis-thetadata`, the five Cargo packages
  and member directories to `praevis-thetadata-*`, Rust imports to
  `praevis_thetadata_*`, and the CLI executable from `theta` to `praevis-thetadata`.
  Updated documentation, tooling, workflow package targets and repository links;
  added the explicit independent-maintenance/non-affiliation statement. Credential
  variables, native session-store identity, wire protocol and upstream evidence
  remain unchanged. Older benchmark checkouts remain supported by the build helper.

- CLI parsing, help/version, status, and logout now run synchronously. Only
  HTTP authentication starts a current-thread Tokio runtime, which ends before
  persistence/output. The async auth library remains caller-runtime-owned;
  credential precedence, record format, output, and exit codes are preserved.
- Recorded the startup change's measured results and limitations in
  [the evaluation](docs/performance/cli-startup.md): Windows median status
  latency improved 10.6-10.9% and auth/save 5.5-6.0% across two runs. Native
  Linux-filesystem status improved 11.5-12.1%, but Linux auth/save showed no
  reliable gain. Tail latency did not consistently improve, and execution from
  Windows-mounted WSL storage regressed. These are synthetic local findings,
  not a universal latency guarantee.

### Security

- Authentication defaults to HTTPS with redirects disabled and explicit
  timeouts. Plain HTTP requires an explicit test opt-in. Credential/session
  secrets are redacted from output; saved records omit passwords and API keys.
- Native-store failures remain explicit errors, with no plaintext or
  process-only persistence fallback. Failed authentication preserves an
  existing saved session. Tests isolate and clean up synthetic profiles.

### Licensing

- Adopted Apache-2.0 for newly authored Rust code and tooling, added the root
  [LICENSE](LICENSE) and [NOTICE](NOTICE), and retained
  [the upstream Apache-2.0 license](crates/praevis-thetadata-proto/LICENSE.upstream).

The initial implementation was recorded on 2026-10-03 (`0caf272`); upstream
monitoring, licensing, source investigation, startup optimization, and its
acceptance documentation followed on 2026-10-04 (`83f429e`, `2b4798a`,
`daa50db`, `af965f7`). These dates describe repository history, not releases.

Changelog structure adapted from [siat-foreign-analysis CHANGELOG.md](https://github.com/joey-huckabee/siat-foreign-analysis/blob/main/CHANGELOG.md)
on 2026-10-04 (source blob `1cf05b7c5f4dabfea95ebf669b2afbef3787c3d3`).
Entries describe this project's implementation; the reference project's
release history is not imported.
