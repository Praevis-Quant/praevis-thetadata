# crates.io prerelease plan

Status: **executed.** `0.1.0-alpha.1` was published on 2026-11-02 UTC
(2026-11-01 US time), `0.1.0-alpha.2` on 2026-11-03 UTC and `0.1.0-alpha.3`
on 2026-11-08, `0.1.0-beta.1` on 2026-11-11, `0.1.0-beta.2` on 2026-11-12 and
`0.1.0`, the first supported release, on 2026-11-13, and the patch
`0.1.1` and `0.1.2` on 2026-11-14, each after owner approval, by hand. From
beta.1 the Python wheels are also on PyPI. The plans below are retained as
the preparation records.

**From `0.1.3`, releases are published only by the release workflow**
([docs/releasing.md](releasing.md)): the user tags the release and approves
the `crates-io` and `pypi` environments, and the workflow publishes to crates.io and PyPI
by trusted publishing and creates the GitHub release with attested
artifacts. Nothing is published by hand, and no tokens are used. `0.1.3`,
published on 2026-11-16, is the first release through it; `0.1.4`
followed on 2026-11-19 and `0.1.5` on 2026-11-22.

## Publication record: 0.2.0

Joey created the annotated tag `v0.2.0` (tag object `f4ffc37bbbb5`) on
`ae7f35268ca4d71acc54f3fd6f7306d625ec4101`, the merge of #289. The tag
was created at 02:18:33 UTC on 2026-12-26. Joey approved `crates-io` first
and `pypi` after the crate checks passed. GitHub published the release
at 05:40:26 UTC the same day.
[Release run](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/51882972724) · [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.2.0)

- The Coordinator reported that the pre-release live check
  `pre-020-anytime-001` on `b6e1a83` passed all seven steps with zero
  drift findings. The full pre-release review found no blockers. Its
  follow-up changed tests, comments and documentation, so the Coordinator
  carried the live result forward to `ae7f352`.
  [Review fixes](https://github.com/Praevis-Quant/praevis-thetadata/pull/289)
- The Trusted Publishing dry run on `ae7f352` passed on attempt four,
  including the publish-path check. GitHub cancelled the macOS arm64
  CLI job on the first three attempts because no runner was assigned.
  [Successful dry run](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/51708677972/attempts/4)
- Trusted Publishing passed on the first tag attempt. All eight native
  Verify publication jobs passed and uploaded their
  `publication-proof-0.2.0-<target>` artifacts.
  [Verification and proof artifacts](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/51882972724#artifacts)
- GitHub published 35 assets. All 31 `SHA256SUMS` entries match GitHub's
  asset digests. The SHA-256 of `SHA256SUMS` is
  `236a8c5316e3ee81ac5451b6143cb01d2c72d10b01c0e4e1337c78c9436e000c`.
  The published title and body match the tagged notes apart from trailing
  whitespace. [GitHub assets](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.2.0) · [Tagged notes](https://github.com/Praevis-Quant/praevis-thetadata/blob/v0.2.0/docs/releases/v0.2.0.md)
- PyPI lists eight wheels for 0.2.0. All eight published digests match
  the release manifest, and all eight wheels are available.
  [PyPI files](https://pypi.org/project/praevis-thetadata/0.2.0/#files)
- The seven crate downloads match both the crates.io sparse index and
  the release manifest. All seven are available.
  [Publish to crates.io](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/51882972724/job/160412292257)

| Crate | SHA-256 of the published archive |
| --- | --- |
| `praevis-thetadata-proto` | `1c710acb4b8a59f9c9e00b69054195d48e72dd427f9b11e22e187f6470e9fdaa` |
| `praevis-thetadata-core` | `07e4f172686327d11452ab6e9fa6e2f98dd2124be857666f4d072a9877372e93` |
| `praevis-thetadata-auth` | `ecfbdbc75896ecba91d831cceeff2f6863482cf3cbdaeda840fdffc61f6c331e` |
| `praevis-thetadata-arrow` | `d13641b19e71143c0c1681cd1dc055a7d6121a54dc6c4b2f289cd2e6f82739bf` |
| `praevis-thetadata-client` | `649fd0667efc34408f68d92ffbb46532778ee18b2072f70dc595635345533748` |
| `praevis-thetadata-cli` | `19583f4626a93ddad5e5d23e7b2b3c4945bfed8610e6be61789c441cb5027a0c` |
| `praevis-thetadata-stream` | `9ca80ca0f1a95c2ec23b73bc8ef17ccfafbbf1f8d3f0f383f2660dbdb17362fe` |

## 0.2.0 publication checklist

Joey approved the 1.0.19 alignment and the 0.2.0 release scope.
The release includes seven crates, eight wheels and 35 GitHub assets.
[Release notes](releases/v0.2.0.md)

1. The Coordinator merges release prep on green CI and confirms push CI
   and the upstream monitor are green on `main`.
2. The Coordinator schedules the pre-release live run on the intended
   release commit with `scripts/live/run.sh --part anytime` and reviews
   the drift report. Use one live session and avoid Wednesday 09:00 CT.
3. After the live run passes, the Coordinator dispatches the Trusted
   Publishing dry run on `main` and confirms the publish-path check passes.
4. The Review Agent reviews the full repository and code. Resolve any
   findings before tagging. If a fix changes the release candidate,
   verify the final commit under the applicable release gates.
5. Joey confirms the changelog date matches the planned tag day. If the
   date changes, merge the one-line correction before tagging. Joey then
   pushes the annotated `v0.2.0` tag and approves `crates-io`, then `pypi`
   after the crate checks pass.
6. After publication, record the registry, checksum and native Verify
   publication evidence. [Release procedure](releasing.md)

## Publication record: 0.1.6

Joey created the annotated tag `v0.1.6` (tag object `3a9526804c0d`) on
`e2a754eaba69870a7d594d189c70ee24c61ad6c9`, the merge of #279. The tag
was dated 2026-12-19 at 23:04:43 UTC−06:00, matching the changelog's
2026-12-19 date. GitHub published the release at 13:01:39 UTC on
2026-12-20. Joey approved `crates-io` first and `pypi` after the crate
checks passed. [Release run](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/50584019134) · [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.6)

- The Coordinator reported a clean pre-release live check
  (`pre-016-anytime-001`) on `e38c0fb`. The tagged commit differs from
  that commit only by the changelog date. The Trusted publishing dry
  run on `e38c0fb` succeeded, including the publish path check.
  [Date correction](https://github.com/Praevis-Quant/praevis-thetadata/pull/279) · [Dry run](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/49877290703)
- All eight native Verify publication jobs passed. The first
  `x86_64-apple-darwin` attempt timed out connecting to GitHub's attestation
  API. The targeted rerun verified the attestation and passed. The
  release run retains eight `publication-proof-0.1.6-<target>` artifacts
  covering release assets, provenance and SBOM attestations, native CLI
  smoke checks and registry verification.
  [Proof artifacts](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/50584019134#artifacts) · [First macOS Intel attempt](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/50584019134/job/156221822307) · [Successful retry](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/50584019134/job/156223341685)
- GitHub published 35 assets. All 31 `SHA256SUMS` entries match GitHub's
  asset digests. The SHA-256 of `SHA256SUMS` is
  `2611eac4d09b59ba72210efbf48b62bced07df6e0e04f663a230ce80ab070d5a`.
  The published title and body match the tagged release notes apart from
  trailing newlines. [GitHub assets](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.6) · [Tagged notes](https://github.com/Praevis-Quant/praevis-thetadata/blob/v0.1.6/docs/releases/v0.1.6.md)
- PyPI lists eight wheels for version 0.1.6. Each wheel's published
  SHA-256 matches the release manifest, and none is yanked.
  [PyPI files](https://pypi.org/project/praevis-thetadata/0.1.6/#files)
- All seven crates.io downloads for version 0.1.6 match the sparse index
  and the release manifest. The sparse index marks all seven as available.
  [Publish to crates.io](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/50584019134/job/156223340855)

| Crate | SHA-256 of the published archive |
| --- | --- |
| `praevis-thetadata-proto` | `9071100a8e776218bc6f7d87bcf01b95871cb916818d8360830c9a80e878573e` |
| `praevis-thetadata-core` | `d47de737e241cd7ab814278dc4ef417f95ad0d27e38bf0b3de3844bfda7e3bd2` |
| `praevis-thetadata-auth` | `eaae41845e069e86e133cc040c9477d35396610ee3f4775e883bfc52d13f3d5d` |
| `praevis-thetadata-arrow` | `ecc158ca6e31b3dbeaa57886264102133afa905f1bde954262db0e4a7a53c800` |
| `praevis-thetadata-client` | `2b188b4f0a0d7a88ed76397f23719221249b6a1c7284233416022a4cc3cf5060` |
| `praevis-thetadata-cli` | `52f73cd87f0e96401efdb89682e41e70d40c5a8faf56737621973bb1c65909cd` |
| `praevis-thetadata-stream` | `70d2976d7651c5ece801d85f0ac8509040501392d301f6323e769c95e5caae38` |

## 0.1.6 publication checklist

Joey approved preparing 0.1.6 and proceeding through the environment
approval sequence. The release covers the 0.1.5 review fixes, diagnostic
error scope and opt-in retry, dependency security refreshes and the updated
release pipeline. See the [release notes](releases/v0.1.6.md).

1. The maintainer merges release prep after CI passes. Confirm CI and the
   upstream monitor are green on `main`.
2. The maintainer runs the pre-release live check with
   `scripts/live/run.sh --part anytime` and dispatches a Trusted publishing
   dry run on `main`. Confirm the dry run and its publish path check pass.
3. Joey checks the changelog date against the tag date. If the date slips,
   the maintainer merges the one-line changelog correction before tagging.
4. Joey pushes the annotated `v0.1.6` tag on the checked commit and
   approves `crates-io`. After crate verification passes, Joey approves
   `pypi`. See the [release procedure](releasing.md).
5. After publication, use the native-runner Verify publication results
   and proof artifacts to write the publication record for all seven
   crates, eight wheels and 35 GitHub release assets.

## Publication record: 0.1.5

**Published 2026-11-22 by the release workflow:** run
[44990591740](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/44990591740)
of `trusted-publishing.yml`, on the annotated tag `v0.1.5` (tag object
`dd0961b2802b`, pushed by the user) on
`3579df8f70cde169f4c691a99222a68ae07a9ab4` (`main` after #232). The user
approved `crates-io`, then `pypi` (the first release with PyPI after
crates.io). All 24 jobs that run on a tag succeeded; the dry-run-only
`publish-path-check` was skipped, as designed.
- **Before tagging:** on `3579df8`, CI, Supply chain, Workflow security,
  Scorecard and Auth performance green; a dry run of the workflow
  (44989583042) green in all 25 jobs; the pre-release live check
  `pre-015-anytime-002` clean (Rust 11 passed and 2 skipped, Python 10
  passed).
- **The run:** gate and build 05:42–05:56 UTC; then, after the approvals,
  crates.io 13:47:51–13:48:31, PyPI 13:52:52–13:53:35, GitHub release
  13:53:38–13:53:51.
- **No tokens:** crates.io and PyPI accepted only the workflow's OIDC
  identity.

**The crates, attested and byte-for-byte (new in `0.1.5`), from the run's
logs:** the `crates` job packaged the seven with Rust 1.100.0 (the hashes
below); `crates-reproducible` repackaged them on an arm64 runner, "7 crates
byte-identical"; `publish-crates` installed the same 1.100.0, repackaged
them before uploading anything, "7 crates byte-identical", and after each
upload downloaded the crate back, "crates.io serves the attested .crate",
7 of 7.

**crates.io:** seven crates in the four waves. Checked independently
(2026-11-22): each `.crate` downloaded from `static.crates.io` is
byte-identical to the release asset, and its SHA-256 equals both
`SHA256SUMS` and the index checksum (7/7). None is yanked, and crates.io
records each as trusted-published from GitHub run 44990591740 on `3579df8`.
Each crate's provenance verifies (below).

| Crate | Published (UTC) | `.crate` SHA-256 (= attested = index = downloaded) |
| --- | --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.5) | 13:48:08 | `1df22f436964ad8a2ad56dd3d6fef3db95d90f63ff18231a4189faad0303fb3d` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.5) | 13:48:11 | `667671a9b62f7ae150f12d1176d8572abced58b60397221fcc3b2644f6c4ffb3` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.5) | 13:48:13 | `153861ac95f4f92773f4045e87b57d2bd9e1fd866c4e742a3b0e4fdbcf720a32` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.5) | 13:48:15 | `997cc756953ee67cd5ddd70d1404edd8ba9db587c77c69a0a32cbda026f52315` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.5) | 13:48:18 | `174f4a301b16cb5b72c55bc3aa9ffe14ac78d0d8fff7022e8377a3b42f5cc74c` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.5) | 13:48:21 | `ff9efba8976255ebfec02f895b197b00c6864f19e69e9ec47e30d32a4e38a964` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.5) | 13:48:26 | `cc90bbedb17ff20431245bc027003d287674ba5f5541e21b6d0b4e92f35b0e94` |

**PyPI:** [`praevis-thetadata` 0.1.5](https://pypi.org/project/praevis-thetadata/0.1.5/),
the latest version: exactly the eight wheels (no sdist), each with the
SHA-256 in `SHA256SUMS` (8/8), none yanked, uploaded 13:53:14–13:53:31.
Their PyPI attestation names `trusted-publishing.yml`, environment `pypi`.

**The GitHub release** [v0.1.5](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.5):
published 13:53:49 UTC, the latest release, not a pre-release, not
immutable, 35 assets (16 artifacts, 7 crates, 8 SBOMs, `SHA256SUMS`, three
bundles); `SHA256SUMS`
`16dd3e708eea94d2779d44c2ce854d698fee8228de60a1be9812bd838a995aa8`. The
body equals the [draft](release-draft-0.1.5.md)'s (apart from the trailing
newline GitHub adds).

**Post-publication checks (the agent's sandbox, Linux aarch64, 2026-11-22):**
- **Checksums:** all 35 assets downloaded; 31/31 `SHA256SUMS` entries pass.
- **Provenance**, with `--signer-workflow .../build-release.yml
  --source-ref refs/tags/v0.1.5`: 31/31 online and 31/31 with the
  `praevis-thetadata-0.1.5.intoto.jsonl` bundle and a trusted root (the
  offline form), the seven crates included.
- **SBOM attestations:** 8/8 executables, 8/8 wheels.
- **The CLI:** the `aarch64-unknown-linux-musl` executable prints
  `praevis-thetadata 0.1.5`.
- **docs.rs:** the six library crates built for 0.1.5. The CLI has no
  library, so docs.rs reports no documentation for it, as for `0.1.4`.
- **The behaviour change, on the published package** (`pip install
  praevis-thetadata==0.1.5` from PyPI, `describe()`, no network to the
  service): `option_history_trade_greeks_all` sends
  `perf_boost_intraday: Some(true)`, and `None` with
  `perf_boost_intraday=False`; `stock_history_trade_quote` sends
  `use_time_based_trade_quote: None`, and `Some(true)` with
  `use_time_based_trade_quote=True`. `corporate_action_split` and
  `corporate_action_dividend` each plan one request. 100 endpoints.
- **Not checked here:** `cargo install praevis-thetadata-cli --locked`
  from crates.io, and Windows and macOS executables (a verification job
  across native runners is planned for `0.1.6`).

## 0.1.5 publication checklist (prepared 2026-11-21)

**Not approved for publication yet.** The user approved the 1.0.18 baseline
for `0.1.5` on 2026-11-20; publishing needs the user's tag and approval of
the release run, as for `0.1.4` ([releasing](releasing.md)).
- **Scope:** the vendor package's 1.0.18 is the compatibility baseline
  (#227); its protocol descriptor is byte-identical to 1.0.17's.
- **Behaviour change (current-day requests only):** `perf_boost_intraday`
  now defaults to `true` on the nine trade-Greeks requests, and
  `use_time_based_trade_quote` to `false` on the two trade-quote requests,
  as in 1.0.18. The CHANGELOG and the release notes give the settings that
  restore `0.1.4`'s results.
- **Added:** `corporate_action_dividend` and `corporate_action_split`
  (Rust, `dispatch`, Python), **not live-verified**: marked so in the
  coverage table, and not supported until the one-time live check in the
  [ROADMAP](ROADMAP.md) runs. That check does not block this release.
- **Not changed:** the login request; option OHLC `expiration` stays a date
  (the `"*"` widening is for `0.2.0`).
- **Unpublished since `0.1.4`:** the 0.1.4 record (#225), the 1.0.18
  research (#226), the vendor baseline harness on 1.0.18 (#228), the robust
  `describe()` overhead gate (#229) and the fuzzing job's coverage-lookup
  fix (#230); none of them is published code.

**As for `0.1.4`, plus the crates as attested artifacts:** seven crates on
crates.io and eight wheels on PyPI by trusted publishing; the GitHub release
with the 16 artifacts, the 7 `.crate` files, 8 SBOMs, `SHA256SUMS` and the
three signed bundles (35 assets). The provenance bundle is now
`praevis-thetadata-0.1.5.intoto.jsonl`.

**Before tagging:**
1. **This release PR is merged,** with CI green on `main`, and the upstream
   monitor green on 1.0.18.
2. **The pre-release live check on the commit to be tagged**
   (`scripts/live/run.sh --part anytime`).
3. **A dry run** of the release workflow on that commit (Actions → Trusted
   publishing → Run workflow): all jobs green, including
   `crates-reproducible` (the crates byte-identical on a second runner), and
   the bundles named `.intoto.jsonl`.

**Release:** as for `0.1.4`: the user pushes the annotated tag `v0.1.5`,
checks the run and approves the `crates-io` and `pypi` environments; the
workflow publishes crates.io (four waves) and PyPI, then the GitHub release
with the notes from the [draft](release-draft-0.1.5.md).

**After publishing:**
1. **Checks:** as for `0.1.4` (checksums, provenance online and with the
   bundles, now also each `.crate` as downloaded from crates.io, SBOM attestations, PyPI provenance, crates.io trusted
   publishing, the crates' hashes and commit, docs.rs, the consumers), and
   that the published Python package's `describe()` shows the new defaults
   (`perf_boost_intraday` sent on a trade-Greeks request,
   `use_time_based_trade_quote` absent on a trade-quote request) and plans
   `corporate_action_split` as one request.
2. **Records:** a "Publication record: 0.1.5" section here, the CHANGELOG
   section dated, and the `0.1.5` row of `releases.md` marked released.

## Publication record: 0.1.4

**Published 2026-11-19 by the release workflow:** run
[44459014045](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/44459014045)
of `trusted-publishing.yml`, on the annotated tag `v0.1.4` (tag object
`9bec0fa845f9`, pushed by the user) on
`13e029aafc6c8bc95036a5bf70023bb112b33009` (`main` after #224). The user
approved the `crates-io` and `pypi` environments.
- **Before tagging:** CI (run 44459013939) green on `13e029a`; a dry run of
  the workflow (44278539478) green in all 22 jobs; the pre-release live check
  `pre-014-anytime-001` on `13e029a` clean (Rust 11 passed and 2 skipped,
  Python 10 passed); and the weekly live run `weekly-20261118` on the same
  commit, all 15 steps exit 0.
- **The run:** gate 04:32 UTC; after the two approvals, PyPI
  05:01:44–05:02:48, crates.io 05:01:45–05:04:20, GitHub release
  05:04:23–05:04:41.
- **No tokens:** crates.io and PyPI accepted only the workflow's OIDC
  identity.

**crates.io:** seven crates in the four waves; each registry checksum equals
the downloaded `.crate` file, every archive names `13e029a` (not dirty), none
is yanked, and crates.io records each as trusted-published from GitHub run
44459014045. The published `core` depends on `jiff` (1.0.1, with
`jiff-core` and `jiff-tzdb`) and no longer on `chrono-tz`.

| Crate | Published (UTC) | `.crate` SHA-256 (index = downloaded) |
| --- | --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.4) | 05:02:35 | `61bed2af84535480907d84c24015b93ec21df1418280af77b9e19b6c44b15f29` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.4) | 05:02:41 | `c1c872a2cfa35e79d71e95d5ae263e2bdaecb9e17fc79576ad0a9a17e8b68af6` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.4) | 05:02:51 | `379d23cff023334233118187cdb3448f2300a235c64fb113b064bed590608dd5` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.4) | 05:03:17 | `633dc3a2e879d5c7b94126e2f5b58b1470718478d1ea06a274dccffe64c5a590` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.4) | 05:03:52 | `6ba16e88fccbc48e5b1bc8739b7b2c26afc839c90f7e4ce1dfb8fc49bbe127db` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.4) | 05:04:09 | `93bf0da90e61643ae7e404db09b07a025a01ad31e6783d084b36f073766dd18c` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.4) | 05:04:14 | `09707307a145e6e8bc9b242a7b4e7d4015457594fea484e0a4b579cb5dbce1b0` |

**PyPI:** [`praevis-thetadata` 0.1.4](https://pypi.org/project/praevis-thetadata/0.1.4/),
the latest version: exactly the eight wheels (no sdist), each with the
SHA-256 in `SHA256SUMS`, none yanked, uploaded 05:02:29–05:02:44. Their PyPI
attestation names `trusted-publishing.yml`, environment `pypi`.

**The GitHub release** [v0.1.4](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.4):
published 05:04:38 UTC, the latest release, not a pre-release, not immutable
(`isImmutable: false`), 28 assets; `SHA256SUMS`
`c3c04cd1f0fd47da37cb2e2f4ad73db53db82a005d070894c302fd37be7802e7`. The tag
peels to `13e029a`.

**Post-publication checks (owner, Windows):** `pip install
praevis-thetadata==0.1.4` works; the Windows CLI zip prints `0.1.4`; all 24
`SHA256SUMS` entries verify; `gh attestation verify` on the Windows CLI names
`build-release.yml@refs/tags/v0.1.4` and `13e029a`.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-19):**
- **Checksums:** all 28 assets downloaded; 24/24 `SHA256SUMS` entries pass.
- **Provenance:** 24/24 online (`--signer-workflow .../build-release.yml
  --source-ref refs/tags/v0.1.4`) and 24/24 with the bundle and a trusted
  root (the offline form).
- **SBOM attestations:** 8/8 executables, 8/8 wheels.
- **New York timestamps (the checklist's check):** a program built against
  the published `praevis-thetadata-core` 0.1.4 from crates.io renders eight
  instants exactly as `0.1.3` (chrono-tz) did, 8/8: the epoch, both sides of
  the 2026-03-08 and 2026-11-01 transitions, mid-summer, and the last day of
  the range (past jiff's latest instant).
- **Executables and wheel here:** the `aarch64-unknown-linux-musl`
  executable is statically linked and the `-gnu` one dynamic; both print
  `praevis-thetadata 0.1.4` and ship `LICENSE`, `NOTICE` and `README.md`. The
  `manylinux_2_28_aarch64` wheel installs offline and passes the release
  smoke test.
- **Archives:** no `tests/` in the client or stream archive.
- **docs.rs** built proto, core, auth, arrow, client and stream; the CLI is
  binary-only.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.4` from crates.io, built and
  ran: proto (100 RPCs), core, auth and auth-store (the native store), arrow
  (an exact decimal and a typed all-null column), client (typed EOD
  validation, 100 endpoints, the planner, the tier's concurrency, requests
  by name) and stream (a parsed quote). The default auth and client
  consumers resolve no keyring or D-Bus packages.

## 0.1.4 publication checklist (prepared 2026-11-18)

**Executed 2026-11-19** ([record above](#publication-record-014)). Kept as
the preparation record.
- **Scope:** one change to published code: `chrono-tz` is replaced by
  `jiff` 1.0 in core (New York's UTC offset from jiff's bundled time-zone
  database); timestamps are unchanged (#223). RUSTSEC-2026-0555 no longer
  applies.
- **API:** no change. `chrono` stays in the public API (its advisory is
  accepted until 2027-02-18).
- **Unpublished since `0.1.3`:** the 0.1.3 record (#219), the advisory
  policy and CI fixes (#222).

**Same set as `0.1.3`:** seven crates on crates.io and eight wheels on PyPI
by trusted publishing; the GitHub release with the 16 artifacts, 8 SBOMs,
`SHA256SUMS` and the three signed bundles.

**Before tagging:**
1. **This release PR is merged,** with CI green on `main`.
2. **The pre-release live check on the commit to be tagged**
   (`scripts/live/run.sh --part anytime`). New York timestamps come from
   jiff now: the scenarios' value checks compare them live.
3. **A dry run** of the release workflow on that commit (Actions → Trusted
   publishing → Run workflow): all jobs green.

**Release:** as for `0.1.3`: the user pushes the annotated tag `v0.1.4`,
checks the run and approves the `crates-io` and `pypi` environments; the
workflow publishes crates.io (four waves) and PyPI, then the GitHub release
with the notes from the [draft](release-draft-0.1.4.md).

**After publishing:**
1. **Checks:** as for `0.1.3` (checksums, provenance online and with the
   bundles, SBOM attestations, PyPI provenance, crates.io trusted
   publishing, the crates' hashes and commit, docs.rs, the consumers), and
   that a New York timestamp renders as before (for example `describe()`
   or a query through the Python package).
2. **Records:** a "Publication record: 0.1.4" section here, the CHANGELOG
   section dated, and the `0.1.4` row of `releases.md` marked released.

## Publication record: 0.1.3

**Published 2026-11-16 by the release workflow,** the first release through
it ([releasing](releasing.md)): run
[43857290715](https://github.com/Praevis-Quant/praevis-thetadata/actions/runs/43857290715)
of `trusted-publishing.yml`, on the annotated tag `v0.1.3` (tag object
`34e3f3b909c2`, pushed by the user) on `f69403504111caa4863c86fbb338c7c005b6c603`
(`main` after #212). The user approved the `crates-io` and `pypi`
environments.
- **Before tagging:** CI (run 43857290534) green on `f694035`; the
  pre-release live check `pre-013-anytime-002` on `f694035` clean (Rust 11
  passed and 2 skipped, Python 10 passed); a dry run of the workflow
  (43840582156) green in all 22 jobs.
- **The run:** gate 11:23 UTC; build, SBOMs, checksums and attestations by
  11:35; after the two approvals, PyPI 12:03:00–12:04:05, crates.io
  12:03:00–12:05:25, GitHub release 12:05:29–12:05:56.
- **No tokens:** crates.io and PyPI accepted only the workflow's OIDC
  identity; nothing was published by hand.

**crates.io:** seven crates in the four waves; each version's registry
checksum equals the downloaded `.crate` file, every archive's
`.cargo_vcs_info.json` names `f694035` (not dirty), none is yanked, and
crates.io records each as trusted-published from GitHub run 43857290715.

| Crate | Published (UTC) | `.crate` SHA-256 (index = downloaded) |
| --- | --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.3) | 12:03:48 | `fb67f53d428b889e5670a53fea72355bc077aa2d603747067909222840578916` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.3) | 12:03:56 | `05654b4fda852e0871c855d699c8037948b112d4992bfae1f0da025c71fcecac` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.3) | 12:04:06 | `b6b8d49b3f2a639fe4707f6b559f994503622bdec2e2e600102658ae1e1f1ff3` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.3) | 12:04:24 | `4cb6c49ae453ee1eba49e40e87e9ff6ea15b5e6dff6e0cf87391f04129b4d588` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.3) | 12:04:59 | `958eab736cdbcc00df48a6fd98cca4c73652b475a24ddaa23ef3179d6cf87297` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.3) | 12:05:17 | `c241aebf17b2f3eb903f974cb8fe8ecaeb5fc0660178b342877543642e78e413` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.3) | 12:05:21 | `8d53440cdd0ab428cd16e135cd375eef4193ebc37661ff33ea3beba5b561fb21` |

**PyPI:** [`praevis-thetadata` 0.1.3](https://pypi.org/project/praevis-thetadata/0.1.3/),
the project's latest version: exactly the eight wheels (no sdist), each with
the SHA-256 listed in the release's `SHA256SUMS`, none yanked, uploaded
12:03:44–12:04:01. Each carries a PyPI attestation whose publisher is
`Praevis-Quant/praevis-thetadata`, workflow `trusted-publishing.yml`,
environment `pypi`.

**The GitHub release** [v0.1.3](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.3):
published 12:05:53 UTC, the repository's latest release, not a pre-release,
**not immutable** (`isImmutable: false`; see [releasing](releasing.md#immutable-releases)),
with 28 assets: 8 CLI archives, 8 wheels, 8 SBOMs, `SHA256SUMS`
(`f7ca8535c81c3103cc756cb08f3c3ce651d879ed8eddd5f1ea1c098862858c69`) and the
three Sigstore bundles. Its notes are the body of the
[release draft](release-draft-0.1.3.md). The remote tag peels to `f694035`.

**Post-publication checks (owner, Windows):** `pip install
praevis-thetadata==0.1.3` installed it; `describe()` of binomial Greeks EOD
with expiration `*` over five days plans 5 parts; the Windows CLI zip runs and
prints `0.1.3`; `gh attestation verify` on it names the signer
`build-release.yml@refs/tags/v0.1.3` and commit `f694035`. All 24
`SHA256SUMS` entries verified. Offline (`--bundle`) verification passed in
the dry run.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-18):**
- **Checksums:** all 28 release assets downloaded; `sha256sum --check
  --strict SHA256SUMS` passes for all 24 entries.
- **Provenance, online:** `gh attestation verify` passes for all 24 files
  with `--signer-workflow .../build-release.yml --source-ref refs/tags/v0.1.3`.
- **Provenance, offline form:** the same 24 pass with `--bundle
  praevis-thetadata-0.1.3.provenance.sigstore.jsonl --custom-trusted-root`
  (a trusted root fetched with `gh attestation trusted-root`).
- **SBOM attestations:** all 8 executables against the CLI SBOM bundle and
  all 8 wheels against the wheel SBOM bundle (`--predicate-type
  https://cyclonedx.org/bom`).
- **Executables and wheel on this platform:** the `aarch64-unknown-linux-musl`
  executable is statically linked and the `aarch64-unknown-linux-gnu` one
  dynamic; both print `praevis-thetadata 0.1.3`, and each archive holds the
  executable, `LICENSE`, `NOTICE` and `README.md`. The
  `manylinux_2_28_aarch64` wheel installs offline into a clean environment
  (Python 3.11) and passes the release smoke test (import, version,
  `describe()`).
- **Archives:** no `tests/` in the client or stream archive; arrow and the
  CLI keep their own tests, as before.
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI is
  binary-only.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.3` from crates.io, built and
  ran: proto (100 RPCs), core, auth and auth-store (the native store), arrow
  (an exact decimal and a typed all-null column), client (typed EOD
  validation, 100 endpoints, the planner, the tier's concurrency, requests
  by name) and stream (a parsed quote). The default auth and client
  consumers resolve no keyring or D-Bus packages.

**Not bit-for-bit reproducible:** the dry run and the tag build of the same
commit gave different checksums for all 24 files. The Linux and macOS
executables are identical between them; the differences are timestamps and
serial numbers in archives and SBOMs, and the Windows linker's timestamp
([ROADMAP](ROADMAP.md#reproducible-release-builds-assurance-after-013)).

## 0.1.3 publication checklist (prepared 2026-11-15; the release workflow)

**Executed 2026-11-16** ([record above](#publication-record-013)). Kept as
the preparation record. The first release through
[the release workflow](releasing.md).
- **Scope:**
  - **Fixed:** `job()`, the Python planned calls and `describe()` split
    option binomial Greeks EOD over every expiration one day per request,
    as the vendor documents ([known issues](endpoints/known-issues.md)); and
    the gRPC client picks its rustls provider explicitly when the
    application installed none (tonic's `tls-ring`), so enabling aws-lc-rs
    elsewhere no longer panics (#197).
  - **Added:** the native session store on macOS (the Keychain, #199);
    prebuilt CLI executables for eight targets; wheels for eight platforms
    (was two).
- **API:** no change.
- **Unpublished since `0.1.2`:** the research notes on the Greeks `version`
  parameter (#194, #198), the emulator's documented refusal, the scenarios,
  the drift check, the TLS provider test and the release workflow itself.

**What is published:**
- **crates.io:** the same seven crates as `0.1.2`. The proto crate stays
  unstable and the stream crate experimental.
- **PyPI:** eight abi3 wheels (`manylinux_2_28` and `musllinux_1_2` for
  x86_64 and aarch64, `win_amd64`, `win_arm64`, `macosx_10_12_x86_64`,
  `macosx_11_0_arm64`). No sdist.
- **The GitHub release:** those wheels, the CLI for eight targets, and
  `SHA256SUMS`, each artifact with a build-provenance attestation.

**Before tagging:**
1. **The release PRs are merged** (the workflow, the docs and this
   checklist), with CI green on `main`.
2. **The pre-release live check on the commit to be tagged**
   (`scripts/live/run.sh --part anytime`). The check of 2026-11-15 ran on
   `4d6bef1`; the macOS Keychain and the workflow came after it, so it runs
   again on the new commit. It includes
   `binomial-greeks-eod-every-expiration`: the whole week records the
   service's real refusal code, and the drift check reports it if it is
   not the modelled `InvalidArgument`.
3. **A dry run** of the release workflow on that commit (Actions → Trusted publishing
   → Run workflow): all 16 artifacts built and checked, `SHA256SUMS`
   written and attested.
4. **Archive review:** as for `0.1.2`, with no `tests/` in the client or
   stream archive (the packaging rehearsal in CI).

**Release:**
1. **The user** pushes the annotated tag `v0.1.3` on that commit.
2. **The workflow** checks the tag, builds, checksums and attests.
3. **The user** approves the `crates-io` and `pypi` environments, after checking the run
   ([what to check](releasing.md#how-a-release-runs)).
4. **The workflow** publishes crates.io in the four waves and PyPI, each from
   its own job once its environment is approved, then the GitHub release,
   marked latest, with the notes from the [draft](release-draft-0.1.3.md).

**After publishing:**
1. **Checks:**
   - `cargo install praevis-thetadata-cli --locked` prints `0.1.3`, and a
     downloaded CLI archive does too;
   - `pip install praevis-thetadata==0.1.3` gets `0.1.3` (an unpinned
     install can lag the index for a few minutes);
   - `pt.describe("option_history_binomial_greeks_eod", symbol="SPY",
     expiration="*", start_date=…, end_date=…)` over five weekdays plans 5
     parts;
   - `sha256sum --check SHA256SUMS` and `gh attestation verify` on the
     release assets; PyPI's attestations and crates.io's trusted-publishing
     marker;
   - the crate hashes and each archive's commit, the consumers and docs.rs,
     as for `0.1.2`.
2. **Records:** a "Publication record: 0.1.3" section here, the CHANGELOG
   section dated, and the `0.1.3` row of `releases.md` marked released.

## Publication record: 0.1.2

**Published 2026-11-14:** the crates from 22:51:33 (proto) to 22:53:22 UTC
(stream), then PyPI, and the GitHub release at 22:53:49 UTC. Approved by
the user. It adds requests by name to the client (`dispatch`, #188 and
#191), after `praevis-data` tried it on `main`.
- **Source:** the owner ran `cargo publish` locally from clean `main` at
  `938fa9e78aeedeeab73113da1ef4e9e94ba14a48` (#192). Every crate's
  `.cargo_vcs_info.json` names that commit, not dirty.
- **CI:** CI (run 43616528303) and Auth performance (43616528160) were green
  on that commit.
- **Live run before publishing** (`pre-012-anytime-001`, at that commit,
  `--part anytime`): all seven steps exited 0. The scenarios passed: Rust 9
  passed and 2 skipped, Python 9 passed. The emulator drift check was
  clean.
- **Tokens** were never in argv or logs.

**Crates:**
- **Order:** proto, core, auth, arrow, client, cli, stream.
- **Checksums:** all seven `.crate` files downloaded from crates.io match
  the index's checksums.
- **Not yanked:** none.
- **Publisher:** `joey-huckabee`.

| Crate | `.crate` SHA-256 (index = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.2) | `d480a672692de41a3dcf71b48573420025cdd032323bdd5fb41bc0a01910b268` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.2) | `8bb1b9aefbf2079a7a23d054af43c9452735c8578ef761f5e9500f2249ad2825` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.2) | `e881169d8e86e1d5e7b641a0d8ab1bad5cdb0ccaf89e48d7f0a757e1c5929077` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.2) | `96453d4983c0e08a712d3b552d5eeec54762e60932e251951118bbffa6977a23` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.2) | `afb4e9f1d7c7e980fad29cd13cd94bed33a71af78b1fcf50c92d7569a1b8539c` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.2) | `d287b3a543c5541e5f4f7ce8fe825bf3e33151dbc84d7c8303ff646a3dc8a4e7` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.2) | `057c828e5b7978739e73e7160afba3a4e78502757be1a430489dfca5eaa87974` |

`praevis-thetadata-py` is not published to crates.io, and neither are the
`publish = false` emulator and scenario crates.

**PyPI:**
- **Release:** [`praevis-thetadata` 0.1.2](https://pypi.org/project/praevis-thetadata/0.1.2/).
- **Upload:** `twine check` passed, then `twine upload` of the two wheels
  from `938fa9e`'s own CI run 43616528303. No sdist.
- **PyPI's SHA-256 equals the CI artifacts:**

| Wheel | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.2-cp310-abi3-manylinux_2_28_x86_64.whl` | `9e796640b73b1b041c51963403153fcafad5e5b37834acbda5d733e3b005ce87` |
| `praevis_thetadata-0.1.2-cp310-abi3-win_amd64.whl` | `349736a5b4e16ee41625505e4ec71c752eb4181b61bc8e766634aa7b1a005232` |

**Tag and release:**
- **Tag:** annotated `v0.1.2`, tag object `f6d667519bfe`, pointing to
  `938fa9e`.
- **Release:** the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.2), **not** a pre-release and marked
  latest, its body taken from the [release draft](release-draft-0.1.2.md),
  with the same two wheels attached.

**Post-publication checks (owner):**
- **Archives:** no `tests/` in the client or stream archive.
- **PyPI:** `pip install praevis-thetadata==0.1.2` installed `0.1.2`. An
  unpinned install right after the upload still got `0.1.1`, from the
  index's lag, as with beta.2.
- **The `0.1.1` fix:** `describe()` of option Greeks EOD with expiration
  `*` over five days plans 5 parts.
- **crates.io:** `cargo search` shows `0.1.2` for all seven crates.

**Post-publication checks, Linux (the agent's sandbox, 2026-11-14):**
- **The crates:** the hashes above, each archive's commit, and none is
  yanked. The client archive contains the `dispatch` module.
- **Archives:** the client and stream archives contain no `tests/`. The
  arrow and CLI archives keep their own tests, as before.
- **PyPI:** the JSON API lists exactly the two wheels above, with those
  SHA-256 values, neither yanked, and `0.1.2` is the project's latest
  version.
- **Tag and release:** the remote tag peels to `938fa9e`. The release is
  not a pre-release, it is the repository's latest, and it carries the two
  wheels.
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI is
  binary-only.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.2` from crates.io, built and
  ran. Each printed its check:
  - `proto`: 100 RPCs;
  - `core`;
  - `auth`, and `auth-store` (the native store);
  - `arrow`: an exact decimal and a typed all-null column;
  - `client`: typed EOD validation, 100 endpoints, the job planner, the
    tier's job concurrency and, new in `0.1.2`, a request by name planned
    in parts with a typed default read, offline;
  - `stream`: a parsed quote.

  The default `auth` and `client` consumers resolve no keyring or D-Bus
  packages. The CLI was not installed here; the owner's `cargo search`
  covers it.
## 0.1.2 publication checklist and order (prepared 2026-11-14)

**Executed 2026-11-14** ([record above](#publication-record-012)). Kept as
the preparation record, approved by the user. The user publishes locally,
with tokens never in argv, logs or shell history.
- **Scope:** one addition to published code, the client's `dispatch`
  module (requests by name, #188 and #191). The Python package's calls go
  through it, with no Python API change.
- **API:** additive; the new types are non-exhaustive. No supported API
  breaks.
- **Unpublished since `0.1.1`:** the records of #189 and #190, and the
  client release consumer's dispatch check.

**Same set as `0.1.1`:** seven crates on crates.io. The proto crate stays
unstable and the stream crate experimental. Two abi3 wheels (`0.1.2`) go
to PyPI and to the GitHub release. No sdist.

**Before publishing:**
1. **This release PR is merged,** with Verify, the Python package job and
   its 3.10-3.13 matrix, and the packaging rehearsal green on Windows and
   Linux.
2. **The pre-release live check on the merged commit**
   (`scripts/live/run.sh --part anytime`), as for `0.1.1`.
3. **Archive review:** as for `0.1.1`, with no `tests/` in the client or
   stream archive.
4. **Approval:** the maintainer's review of the merged commit, then the
   user's approval of that exact commit.

**Publish** in the same four waves as `0.1.1` (proto, core and auth; arrow;
client; CLI and stream), each waiting until the index serves the previous
crates.

**Then PyPI** (the user, by hand, after wave 4):
- **What:** `twine check`, then `twine upload` of the two wheels from the
  published commit's CI run:
  - `praevis_thetadata-0.1.2-cp310-abi3-win_amd64.whl`;
  - `praevis_thetadata-0.1.2-cp310-abi3-manylinux_2_28_x86_64.whl`.
- **The token** comes from the environment only.
- **No sdist,** and nothing in CI uploads.

**After publishing:**
1. **Tag:** an annotated tag `v0.1.2` on the published commit.
2. **GitHub release:** from the [draft](release-draft-0.1.2.md), not a
   pre-release, marked latest, with the same two wheels attached.
3. **Checks:**
   - `cargo install praevis-thetadata-cli --locked` prints `0.1.2`;
   - `pip install --upgrade praevis-thetadata` gets `0.1.2`;
   - the crate hashes and each archive's commit, the consumers (the
     client consumer now dispatches by name) and docs.rs, as for `0.1.1`.
4. **Records:** a "Publication record: 0.1.2" section here, the CHANGELOG
   section dated, and the `0.1.2` row of `releases.md` marked released.

## Publication record: 0.1.1

**Published 2026-11-14:** the crates from 04:56:39 (proto) to 05:00:02 UTC
(stream), then PyPI and the GitHub release within minutes. Approved by
the user. A
patch of `0.1.0` with one fix: option Greeks EOD over every expiration is
planned one day per request ([known issues](endpoints/known-issues.md)).
- **Source:** the owner ran `cargo publish` locally from clean `main` at
  `2f5d8fea7b7fe0723cb016565461844da5b362ac` (#187). Every crate's
  `.cargo_vcs_info.json` names that commit, not dirty. The dispatch API
  (#188, for `0.1.2`) came later and is not in it.
- **CI:** CI (run 43516604053) and Auth performance (43516604147) were green
  on that commit.
- **Live run before publishing** (`pre-011-anytime-001`, at that commit,
  `--part anytime`): all seven steps exited 0. The scenarios passed: Rust 9
  passed and 2 skipped, Python 9 passed, including
  `greeks-eod-every-expiration` whole and as a job. The emulator drift check
  was clean.
- **Tokens** were never in argv or logs.

**Crates:**
- **Order:** proto, core, auth, arrow, client, cli, stream, published
  04:56:39 to 05:00:02 UTC.
- **Checksums:** all seven `.crate` files downloaded from crates.io match
  the index's checksums.
- **Not yanked:** none.
- **Publisher:** `joey-huckabee`.

| Crate | `.crate` SHA-256 (index = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.1) | `9baeb522f9634792aa507efc1904f9ab74b79e3e17312331a2ca6c22386bc8a1` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.1) | `0b0ee04fc3458ffd4bc4cd1272e796aaca99774f2955ddbd2faec595a7b60b2d` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.1) | `3c7dcbe7714afd7661bc505cf25b4edf188ae046ca38c49982d06b60454b4f85` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.1) | `b52df521b6115a4a72f7b6e3cbf2d726f6d09066de52435250f29ff47468f07b` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.1) | `e6ffcf189bbfd872b36db9e5510831b3bb8954f432f12d5f67afe21ea8c04329` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.1) | `2dcf7f2acb9d67e01273a5ec26fb825decdc05f48194206414162206e23e4b05` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.1) | `be0085149d8cc7931e5a88dcb55c09cb9687ce694154b66c1a7a742788ece8c5` |

`praevis-thetadata-py` is not published to crates.io, and neither are the
`publish = false` emulator and scenario crates.

**PyPI:**
- **Release:** [`praevis-thetadata` 0.1.1](https://pypi.org/project/praevis-thetadata/0.1.1/).
- **Upload:** `twine check` passed, then `twine upload` of the two wheels
  from `2f5d8fe`'s own CI run 43516604053. No sdist.
- **PyPI's SHA-256 equals the CI artifacts:**

| Wheel | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.1-cp310-abi3-manylinux_2_28_x86_64.whl` | `ce464265526cc5f1e8a6ba30ca51b5609d8600245ad4a245ddf06e5feb95cd31` |
| `praevis_thetadata-0.1.1-cp310-abi3-win_amd64.whl` | `76fb48a61eacaf3001ddb39ab927b41c4d6449af8fde629b1e15188269f4342e` |

**Tag and release:**
- **Tag:** annotated `v0.1.1`, tag object `fe0061693905`, pointing to
  `2f5d8fe`.
- **Release:** the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.1), **not** a pre-release and marked
  latest, its body taken from the [release draft](release-draft-0.1.1.md),
  with the same two wheels attached.

**Post-publication checks (owner):**
- **PyPI:** a fresh `pip install praevis-thetadata` got `0.1.1`.
- **The fix:** `describe()` of option Greeks EOD with expiration `*` over
  2026-11-09 to 2026-11-13 plans 5 parts.
- **crates.io:** `cargo search` shows `0.1.1` for all seven crates.

**Post-publication checks, Linux (the agent's sandbox, 2026-11-14):**
- **The crates:** the hashes above, and none is yanked.
- **Archives:** the client and stream archives contain no `tests/`, as for
  `0.1.0`. The arrow and CLI archives keep their own tests, as before.
- **PyPI:** the JSON API lists exactly the two wheels above, with those
  SHA-256 values, neither yanked, and `0.1.1` is the project's latest
  version.
- **Tag and release:** the remote tag peels to `2f5d8fe`. The release is
  not a pre-release, it is the repository's latest, and it carries the two
  wheels.
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI is
  binary-only.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.1` from crates.io, built and
  ran. Each printed its check:
  - `proto`: 100 RPCs;
  - `core`;
  - `auth`, and `auth-store` (the native store);
  - `arrow`: an exact decimal and a typed all-null column;
  - `client`: typed EOD validation, 100 endpoints, the job planner and the
    tier's job concurrency, offline;
  - `stream`: a parsed quote.

  The default `auth` and `client` consumers resolve no keyring or D-Bus
  packages. The CLI was not installed here; the owner's `cargo search`
  covers it.

## 0.1.1 publication checklist and order (prepared 2026-11-13)

**Executed 2026-11-14** ([record above](#publication-record-011)). Kept as
the preparation record, approved by the user. The user publishes locally, with tokens never in argv, logs
or shell history.
- **Scope:** one fix to published code. `job()`, the Python planned calls
  and `describe()` split option Greeks EOD over every expiration one day
  per request ([known issues](endpoints/known-issues.md)).
- **API:** a new provided method on the sealed `Endpoint` trait. No
  supported API breaks.
- **Unpublished since `0.1.0`:** the `live_p0` date parsing, the live
  script's ISO dates, the emulator and the scenarios.

**Same set as `0.1.0`:** seven crates on crates.io. The proto crate stays
unstable and the stream crate experimental. Two abi3 wheels (`0.1.1`) go
to PyPI and to the GitHub release. No sdist.

**Before publishing:**
1. **This release PR is merged,** with Verify, the Python package job and
   its 3.10-3.13 matrix, and the packaging rehearsal green on Windows and
   Linux.
2. **Archive review:** as for `0.1.0`, with no `tests/` in the client or
   stream archive.
3. **Approval:** the maintainer's review of the merged commit, then the
   user's approval of that exact commit.
4. **Optional, recommended:** the live scenarios
   (`scripts/live/run.sh --part anytime`), which now include the Greeks EOD
   wildcard week: refused whole, and answered by the job in five parts.

**Publish** in the same four waves as `0.1.0` (proto, core and auth; arrow;
client; CLI and stream), each waiting until the index serves the previous
crates.

**Then PyPI** (the user, by hand, after wave 4):
- **What:** `twine check`, then `twine upload` of the two wheels from the
  published commit's CI run:
  - `praevis_thetadata-0.1.1-cp310-abi3-win_amd64.whl`;
  - `praevis_thetadata-0.1.1-cp310-abi3-manylinux_2_28_x86_64.whl`.
- **The token** comes from the environment only.
- **No sdist,** and nothing in CI uploads.

**After publishing:**
1. **Tag:** an annotated tag `v0.1.1` on the published commit.
2. **GitHub release:** from the [draft](release-draft-0.1.1.md), not a
   pre-release, marked latest, with the same two wheels attached.
3. **Checks:**
   - `cargo install praevis-thetadata-cli --locked` prints `0.1.1`;
   - `pip install --upgrade praevis-thetadata` gets `0.1.1`;
   - `pt.describe("option_history_greeks_eod", symbol="SPY", expiration="*",
     start_date=…, end_date=…)` over five weekdays plans 5 parts;
   - the crate hashes, the consumers and docs.rs, as for `0.1.0`.
4. **Records:** a "Publication record: 0.1.1" section here, the CHANGELOG
   section dated, and the `0.1.1` row of `releases.md` marked released.

## Publication record: 0.1.0

**Published 2026-11-13, about 17:15-17:25 UTC,** approved by the user. The
first supported release
([declared surface](releases.md#010-scope-record-user-2026-11-12), with its
[known gaps](releases.md#known-gaps-shipped-in-010)), after the
release-candidate evidence passed
([record](performance/rc-0.1.0-evidence.md)).
- **Source:** the owner ran `cargo publish` locally from clean `main` at
  `d056e833883ec41dafc0a39af9511fd48a4d4b29` (#180).
- **CI:** CI (run 43468071990) and Auth performance (43468072406) were green
  on that commit.
- **Tokens** were never in argv or logs.

**Crates:**
- **Order:** proto, core, auth, arrow, client, cli, stream. Each was
  "Published".
- **Checksums:** all seven registry checksums match the local `.crate`
  files.
- **Not yanked:** none.
- **Publisher:** `joey-huckabee`.

| Crate | `.crate` SHA-256 (registry = local = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0) | `96041c2e1d472233b44577a59cf039693c81e4b63880298883e7fdbac636807f` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0) | `ec773d5fe057c492e5e5fc0933f6f7068df7777c7a394ef93d529343dd684b03` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0) | `d85a75a374041c5bde1753e8e5a0a9adb7f91b44902ec517bea4a174f248bb98` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.0) | `3fe7b78da241a5cbc7acf69d4907619a268b5bd36050dd9cb559863d3fb2733f` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0) | `4990f04d03a1281007f4bb5dd5d1c4bbc5874721d19354fdae3e6629a9ccf3e4` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0) | `fcb52f82048d7358c5af8e9ecc1b1af1dd135e966fe06f0de3ed5fbcea441e92` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.0) | `57afd2a4ca0db2b6d756a6b0cec55223acb421f15752eb1e04a280c99a6e6905` |

`praevis-thetadata-py` is not published to crates.io, and neither are the
`publish = false` emulator and scenario crates.

**PyPI:**
- **Release:** [`praevis-thetadata` 0.1.0](https://pypi.org/project/praevis-thetadata/0.1.0/), the first final (not
  pre-release) version.
- **Upload:** `twine check` passed, then `twine upload`, with the token from
  the environment only, of the two wheels from `d056e83`'s own CI run
  43468071990. No sdist.
- **PyPI's SHA-256 equals the CI artifacts:**

| Wheel | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.0-cp310-abi3-manylinux_2_28_x86_64.whl` | `b66ea7013b80b2a5609245c211bc4263309f75123b18f6afc511cfc090a8e013` |
| `praevis_thetadata-0.1.0-cp310-abi3-win_amd64.whl` | `591c93608bfc602f24a11f2c9e787aa376190826a12b0f215fab145d0f4b3a16` |

**Tag and release:**
- **Tag:** annotated `v0.1.0`, tag object `a49bf9c6b30b`, pointing to
  `d056e83`.
- **Release:** the [GitHub release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0), **not** a pre-release and marked
  latest, its body taken from the [release draft](release-draft-0.1.0.md),
  with the same two wheels attached.

**Post-publication checks (owner):**
- **The CLI, with no version pin:** `cargo install praevis-thetadata-cli
  --locked` installed and printed `praevis-thetadata 0.1.0`.
- **PyPI:** a plain `pip install praevis-thetadata`, with no `--pre`,
  installed `0.1.0` on Windows (Python 3.12) and on WSL Ubuntu 24.04.
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI has
  no documentation build, which is expected: it is binary-only.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-13):**
- **The crates:** all seven `.crate` files downloaded from crates.io match
  the SHA-256 values above and the crates.io index's checksums, and none is
  yanked.
- **Archives:** the client and stream archives contain no `tests/`, as the
  checklist required. The CLI archive keeps its own self-contained tests,
  as before.
- **PyPI:** the JSON API lists exactly the two wheels above, with those
  SHA-256 values, neither yanked, and `0.1.0` is the project's latest
  version.
- **Tag and release:** the remote tag peels to `d056e83`. The release is
  not a pre-release, it is the repository's latest, and it carries the two
  wheels.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.0` from crates.io, built and
  ran. Each printed its check:
  - `proto`: 100 RPCs;
  - `core`;
  - `auth`, and `auth-store` (the native store);
  - `arrow`: an exact decimal and a typed all-null column;
  - `client`: typed EOD validation, 100 endpoints, the job planner and the
    tier's job concurrency, offline;
  - `stream`: a parsed quote.

  The default `auth` and `client` consumers resolve no keyring or D-Bus
  packages.
- **The CLI:** `cargo install praevis-thetadata-cli --locked`, with no
  version, built from crates.io and printed `praevis-thetadata 0.1.0`.

## 0.1.0 publication checklist and order (prepared 2026-11-13)

**Executed 2026-11-13** ([record above](#publication-record-010)). Kept as
the preparation record. **Approved by the user on 2026-11-13** (crates.io, PyPI and GitHub, as for the
betas), to publish the same day once the release-candidate evidence is in.
The user publishes locally, with tokens never in argv, logs or shell
history.
- **Scope:** the
  [0.1.0 declared surface](releases.md#010-scope-record-user-2026-11-12),
  with its [known gaps](releases.md#known-gaps-shipped-in-010).
- **No supported API changed since beta.2.**
- **Published code since the release candidate (`78c95dd`)** changed only
  in packaging:
  - the client's build script no longer generates the test fixture;
  - the client and stream archives exclude `tests/`;
  - the emulator is a path-only dev-dependency, stripped from the
    published manifests.

**Same set as the betas:**
- **crates.io:** seven crates. `praevis-thetadata-stream` stays
  experimental and `praevis-thetadata-proto` unstable.
- **Not on crates.io:** `praevis-thetadata-py`, and the `publish = false`
  emulator and scenario crates.
- **Python:** two abi3 wheels (`0.1.0`) go to PyPI and to the GitHub
  release. No sdist.

**Before publishing:**
1. **The release-candidate evidence is complete:** done 2026-11-13.
   Section (b) of [the evidence record](performance/rc-0.1.0-evidence.md)
   passed: 47 option wrappers in Python, and 50 option RPCs with equal
   values in Rust.
2. **This release PR is merged,** with Verify, the Python package job and
   its 3.10-3.13 matrix, and the packaging rehearsal green on Windows and
   Linux.
3. **Archive review:** the rehearsal's file lists and hashes, the license
   files, no forbidden inputs, and no `tests/` in the client or stream
   archive.
4. **Approval:** the maintainer's final review of the merged commit. The
   user approved publishing it.

**Publish, in dependency order,** each step waiting until the index serves
the previous crates:

| Wave | Crates | Depends on |
| ---: | --- | --- |
| 1 | `praevis-thetadata-proto`, `praevis-thetadata-core`, `praevis-thetadata-auth` | — |
| 2 | `praevis-thetadata-arrow` | core, proto |
| 3 | `praevis-thetadata-client` | auth, arrow, core, proto |
| 4 | `praevis-thetadata-cli`, `praevis-thetadata-stream` | auth; none (the client is only a stream dev-dependency) |

**Then PyPI** (the user, by hand, after wave 4):
- **What:** `twine check`, then `twine upload` of the two wheels from the
  published commit's CI run (artifacts `wheel-windows-latest` and
  `wheel-ubuntu-latest`):
  - `praevis_thetadata-0.1.0-cp310-abi3-win_amd64.whl`;
  - `praevis_thetadata-0.1.0-cp310-abi3-manylinux_2_28_x86_64.whl`.
- **The token** comes from the environment (`TWINE_USERNAME=__token__`,
  `TWINE_PASSWORD`). It is never in argv, logs or shell history.
- **No sdist,** and nothing in CI uploads.
- **A PyPI version can be yanked but never replaced.**

**After publishing:**
1. **Tag:** an annotated tag `v0.1.0` on the published commit.
2. **GitHub release:** from the [draft](release-draft-0.1.0.md), **not**
   marked as a prerelease (the latest release), with the same two wheels
   attached.
3. **Checks on Windows and Linux:**
   - `cargo install praevis-thetadata-cli --locked` (no version needed now)
     prints `praevis-thetadata 0.1.0`;
   - the crates.io-only consumers build and run;
   - the downloaded `.crate` hashes match the index, and none is yanked;
   - docs.rs builds the six library crates;
   - `pip install praevis-thetadata` (no `--pre`) resolves `0.1.0` in a clean
     venv and imports, with PyPI's SHA-256 equal to the CI artifacts.
     Allow a minute for the index, as on beta.2.
4. **Records:** a "Publication record: 0.1.0" section here, the CHANGELOG
   section dated, the `0.1.0` row of `releases.md` marked released, and the
   ROADMAP updated.

## Publication record: 0.1.0-beta.2

**Published 2026-11-12,** approved by the user. One deliberate breaking change
after the beta.1 freeze ([ADR-0021](adr/0021-per-call-library.md)).
- **Source:** the owner ran `cargo publish` locally from clean `main` at
  `3bf6266773457eb13f240baa3c68e67fd2de6e43` (#164).
- **CI:** CI and Auth performance were green on that commit.
- **Tokens** were never in argv or logs.

**Pre-publication live smoke test (owner):** the CI `win_amd64` wheel on
Python 3.12, against an options PRO account:
- **Tier:** `PRO`, `default_concurrency` 8.
- **Calls:** vendor-named `stock_history_eod` (5 rows); `query` of
  `calendar_year` (12 rows); `batches` of `option_history_eod` for SPY,
  2024-06-03 to 2024-06-07 (45,744 rows, 12.9 s); `to_parquet` with
  `concurrency=2` and `timeout=120` (18,200 rows).
- **The per-call timeout:** 1 ms failed as expected (`QueryFailed`).
- **`twine check`** passed both wheels.

**Crates:**
- **Order:** proto, core, auth, arrow, client, cli, stream. Each was
  "Published".
- **Checksums:** all seven registry checksums match the local `.crate`
  files.
- **Not yanked:** none.
- **Publisher:** `joey-huckabee`.

| Crate | `.crate` SHA-256 (registry = local = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0-beta.2) | `008d5476139f3a1161ccc902798704d320ae4de7e8929152bdbbc7a7836f667e` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0-beta.2) | `35d5f99f9f11dc928692749987108f29dd5fd731de697460e05e1e109c67a920` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0-beta.2) | `bdb49582da640547edab9445d71f8db546f79d4c5e1d7f8bcfb5ba9ddc5d6f7c` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.0-beta.2) | `1f6139461cb4bb205aae552e57bfd5b140223efa2b11405e39133e0258625803` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0-beta.2) | `55850795b19c7b2683229fe436bf622688045065a7f79b4c4d71c9a397227d0c` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0-beta.2) | `0ca0406bcfb9a195a21de62ad3fcb1fcb89c9d1e2533772586f7b50909586590` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.0-beta.2) | `58d6b8768886808c8d805644eb0ab1e5e34b1a2150d0d4ede3151fcf98ad284f` |

`praevis-thetadata-py` is not published to crates.io.

**PyPI:**
- **Release:** [`praevis-thetadata` 0.1.0b2](https://pypi.org/project/praevis-thetadata/0.1.0b2/).
- **Upload:** `twine upload`, with the token from the environment only, of
  the two wheels from `3bf6266`'s own CI run 43162656479. No sdist.
- **PyPI's SHA-256 equals the CI artifacts:**

| Wheel | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.0b2-cp310-abi3-manylinux_2_28_x86_64.whl` | `49fc951895a1005dcd7c7634680186fd989d2f298dc60a8c35174ee6a5a15a59` |
| `praevis_thetadata-0.1.0b2-cp310-abi3-win_amd64.whl` | `ec2063e44df42e63e4ec1a485d02e354de995210eb9ea956999d87058f94d72e` |

**Tag and release:**
- **Tag:** annotated `v0.1.0-beta.2`, tag object `95cbb53b50c0`, pointing
  to `3bf6266`.
- **Release:** the
  [GitHub pre-release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-beta.2),
  its body taken from the [release draft](release-draft-0.1.0-beta.2.md),
  with the same two wheels attached.

**Post-publication checks (owner):**
- **The CLI:** `cargo install praevis-thetadata-cli --version 0.1.0-beta.2
  --locked` printed the version.
- **PyPI:** `pip install --pre praevis-thetadata` imported `0.1.0-beta.2` on
  WSL Ubuntu 24.04 and on Windows, pinned and unpinned.
- **Index lag:** the first Windows attempt, seconds after the upload,
  resolved beta.1 because PyPI's index had not caught up. A retry a minute
  later got beta.2.
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI has
  no documentation build, which is expected: it is binary-only.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-12):**
- **The crates:** all seven `.crate` files downloaded from crates.io match
  the SHA-256 values above and the crates.io index's checksums, and none is
  yanked.
- **PyPI:** the JSON API lists exactly the two wheels above, with those
  SHA-256 values, neither yanked.
- **Tag and release:** the remote tag peels to `3bf6266`; the release is a
  pre-release with the two wheels.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, resolved `0.1.0-beta.2` from crates.io,
  built and ran. Each printed its check:
  - `proto`: 100 RPCs;
  - `core`;
  - `auth`, and `auth-store` (the native store);
  - `arrow`: an exact decimal and a typed all-null column;
  - `client`: typed EOD validation, 100 endpoints, the job planner and the
    tier's job concurrency, offline;
  - `stream`: a parsed quote.

  The default `auth` and `client` consumers resolve no keyring or D-Bus
  packages.
- **The CLI:** `cargo install praevis-thetadata-cli --version 0.1.0-beta.2
  --locked` from crates.io built and printed `praevis-thetadata
  0.1.0-beta.2`.

## Beta.2 publication checklist and order (prepared 2026-11-12)

**Executed 2026-11-12** ([record above](#publication-record-010-beta2)). Kept as
the preparation record. **Needs the user's approval.** The user publishes locally, with tokens never
in argv, logs or shell history. Scope: one deliberate breaking change after
the beta.1 freeze ([ADR-0021](adr/0021-per-call-library.md)); everything else
is as published in beta.1.

**Same set as beta.1:**
- **crates.io:** seven crates. `praevis-thetadata-stream` stays experimental
  and `praevis-thetadata-proto` unstable.
- **Python:** `praevis-thetadata-py` is not on crates.io. Its two abi3 wheels
  (`0.1.0b2`) go to PyPI and to the GitHub release. No sdist.

**Before publishing:**
1. **This bump PR is merged,** with Verify, the Python package job and its
   3.10-3.13 matrix, and the packaging rehearsal green on Windows and Linux.
2. **Archive review:** the rehearsal's file lists and hashes, the license
   files, and no forbidden inputs.
3. **Approval:** the maintainer's final review of the merged commit, then
   the user's approval of that exact commit.

**Publish, in dependency order,** each step waiting until the index serves
the previous crates:

| Wave | Crates | Depends on |
| ---: | --- | --- |
| 1 | `praevis-thetadata-proto`, `praevis-thetadata-core`, `praevis-thetadata-auth` | — |
| 2 | `praevis-thetadata-arrow` | core, proto |
| 3 | `praevis-thetadata-client` | auth, arrow, core, proto |
| 4 | `praevis-thetadata-cli`, `praevis-thetadata-stream` | auth; none (the client is only a stream dev-dependency) |

**Then PyPI** (the user, by hand, after wave 4):
- **What:** `twine check`, then `twine upload` of the two wheels from the
  published commit's CI run (artifacts `wheel-windows-latest` and
  `wheel-ubuntu-latest`):
  - `praevis_thetadata-0.1.0b2-cp310-abi3-win_amd64.whl`;
  - `praevis_thetadata-0.1.0b2-cp310-abi3-manylinux_2_28_x86_64.whl`.
- **The token** comes from the environment (`TWINE_USERNAME=__token__`,
  `TWINE_PASSWORD`). It is never in argv, logs or shell history.
- **No sdist,** and nothing in CI uploads.
- **A PyPI version can be yanked but never replaced.**

**After publishing:**
1. **Tag:** an annotated tag `v0.1.0-beta.2` on the published commit.
2. **GitHub release:** from the [draft](release-draft-0.1.0-beta.2.md),
   marked as a prerelease, with the same two wheels attached.
3. **Checks on Windows and Linux:**
   - `cargo install praevis-thetadata-cli --version 0.1.0-beta.2 --locked`
     prints the version;
   - the crates.io-only consumers build and run;
   - the downloaded `.crate` hashes match the index, and none is yanked;
   - docs.rs builds;
   - `pip install --pre praevis-thetadata` resolves `0.1.0b2` in a clean
     venv and imports, with PyPI's SHA-256 equal to the CI artifacts.
4. **Records:** a "Publication record: 0.1.0-beta.2" section here, the
   CHANGELOG section dated, and the beta.2 row of `releases.md` marked
   released.

## Publication record: 0.1.0-beta.1

**Published 2026-11-11 at about 17:10 UTC,** approved by the user after the
live checks (`err-notfound-001`, and the WSL Linux run).
- **Source:** the owner ran `cargo publish` locally from clean `main` at
  `c0c3dbe2cf13a7cfa8b70d94daa973e024991cf6` (#156).
- **CI:** CI and Auth performance were green on that commit.
- **The token** was never in argv or logs.

**Crates:**
- **Order:** proto, core, auth, arrow, client, cli, stream. Each was
  "Published", and cargo waited for the index before the next.
- **Checksums:** all seven registry checksums match the local `.crate`
  files.
- **Not yanked:** none.
- **Publisher:** `joey-huckabee`.

| Crate | `.crate` SHA-256 (registry = local = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0-beta.1) | `8cecb0c0a67474e01efdf49951808ec7241c5ecaa1f9837d9d9c0fc26b65c3bc` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0-beta.1) | `d2f4b195fe2c906a40ee33ff502476c352fb453ca957227d7d43f863a810ce42` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0-beta.1) | `23bbd4a00dfada5aec9ce371c9a92915ac64bfa886cfad1b1502a7e649ed5346` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.0-beta.1) | `96aa964b01a88fc4def20fa42adfe8c337dab705a1face34f5ecbaf599096787` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0-beta.1) | `cee668961265da5c0fd11c98e764b177bb0d2425e956f37bec88d948f3c094e9` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0-beta.1) | `5b239ef5222c78b14b5821bed316a46859062ddd9229fbcbee0aeda1201914ae` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.0-beta.1) | `c62a89a7dda6f8e29fdf396248d9cb03cd79d8adc467c8da03dbf668956a0b16` |

`praevis-thetadata-py` is not published to crates.io.

**PyPI** (first upload of the project):
- **Release:** [`praevis-thetadata` 0.1.0b1](https://pypi.org/project/praevis-thetadata/0.1.0b1/).
- **Upload:** `twine check` passed. `twine upload`, with the token from the
  environment only, uploaded the two wheels from `da57cab`'s CI run
  43021749387. No sdist.
- **Why those wheels:** between `da57cab` and `c0c3dbe`, only a CI step
  name and a `pyproject.toml` comment differ, so the wheels match the
  tagged source.
- **PyPI's SHA-256 equals the CI artifacts:**

| Wheel | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.0b1-cp310-abi3-manylinux_2_28_x86_64.whl` | `7f690072cd34ed497644fbe97e060e6c7129e77485ccf8814e6412123e303913` |
| `praevis_thetadata-0.1.0b1-cp310-abi3-win_amd64.whl` | `ca079ee65e4772f975ee1d51d8d473f1c0ac1c7463d9eb56fb584be268a01ca3` |

**Tag and release:**
- **Tag:** annotated `v0.1.0-beta.1`, tag object `18ac0433a9b1`, pointing
  to `c0c3dbe`.
- **Release:** the
  [GitHub pre-release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-beta.1),
  its body taken from the [release draft](release-draft-0.1.0-beta.1.md),
  with the same two wheels attached.

**Post-publication checks (owner):**
- **The CLI, Windows:** `cargo install praevis-thetadata-cli --version
  0.1.0-beta.1 --locked` printed `praevis-thetadata 0.1.0-beta.1`.
- **PyPI:** `pip install --pre praevis-thetadata` from PyPI into clean
  venvs imported `0.1.0-beta.1` with 81 vendor-named methods, on:
  - Windows (Python 3.12);
  - WSL Ubuntu 24.04 (Python 3.12.3, glibc 2.39).
- **docs.rs** built proto, core, auth, arrow, client and stream. The CLI
  has no documentation build, which is expected: it is binary-only, as
  before.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-11):**
- **The crates:** all seven `.crate` files downloaded from crates.io match
  the SHA-256 values above and the crates.io index's checksums, and none is
  yanked.
- **Crates.io-only consumers:** copies of `tools/release-consumers`, with
  the staging registry removed, built and ran against crates.io. Each
  printed its check:
  - `proto`: 100 RPCs;
  - `core`;
  - `auth`, and `auth-store` (the native store);
  - `arrow`: an exact decimal and a typed all-null column;
  - `client`: the frozen surface compiled; 100 endpoints, the planner and
    the tier scheduler offline;
  - `stream`: a parsed quote.

  The default `auth` and `client` consumers resolve no keyring or D-Bus
  packages.
- **The CLI:** `cargo install praevis-thetadata-cli --version 0.1.0-beta.1
  --locked` from crates.io built and printed `praevis-thetadata
  0.1.0-beta.1`.

## Beta.1 publication checklist and order (prepared 2026-11-11)

**Executed 2026-11-11** ([record above](#publication-record-010-beta1)). Kept as
the preparation record. **Approved by the user, conditional on the remaining live checks.** The user
runs `cargo publish` locally, with the token never in argv or logs.
Scope: [beta.1 scope record](releases.md#beta1-scope-record-user-2026-11-10);
the API-freeze checklist must be complete.

**Same crate set as alpha.3:**
- **Seven crates are published.** `praevis-thetadata-stream` is published
  but documented as experimental and outside the freeze.
  `praevis-thetadata-proto` is published and documented as unstable.
- **`praevis-thetadata-py` is not published to crates.io** (`publish = false`).
  **Its abi3 wheels go to PyPI** as `praevis-thetadata` `0.1.0b1` (user
  decision 2026-11-11; the step after the crates waves), and to the GitHub
  release. No sdist this time.
- **Nothing else** is unpublished, or newly published.

**Before publishing:**
1. **The live checks pass:**
   - `err-notfound-001` (`live_p0 not-found`, the error review's open
     question): **done 2026-11-11.** The two cases are identical, so
     `NoData` stands as documented;
   - the WSL Linux run.

   The checklist's error item is then ticked or recorded.
2. **This bump PR is merged last,** after the API-freeze PRs, with Verify,
   the Python package job and the packaging rehearsal green on Windows and
   Linux. The rehearsal packages all seven crates, stages them in the order
   below, and builds the external consumers outside the workspace (the
   client consumer compiles the frozen surface). It also installs the CLI.
   The Python job builds the abi3 wheels, installs them into a clean
   environment and runs the consumer examples.
3. **Archive review:** the per-package file lists and hashes from the
   rehearsal. Check the LICENSE and NOTICE copies (plus `LICENSE.upstream`
   in proto), and that there are no `artifacts/`, captures, `.env` files,
   keys or report files.
4. **The maintainer's final local review** on the merged commit, then the
   user's go-ahead for that exact commit.

**Publish, in dependency order,** each step waiting until the index serves
the previous crates:

| Wave | Crates | Depends on |
| ---: | --- | --- |
| 1 | `praevis-thetadata-proto`, `praevis-thetadata-core`, `praevis-thetadata-auth` | — |
| 2 | `praevis-thetadata-arrow` | core, proto |
| 3 | `praevis-thetadata-client` | auth, arrow, core, proto |
| 4 | `praevis-thetadata-cli`, `praevis-thetadata-stream` | auth; none (the client is only a stream dev-dependency) |

**Then PyPI** (the user, by hand, after wave 4):
- **What:** upload the two CI-tested wheels from `da57cab`'s CI run
  (artifacts `wheel-windows-latest` and `wheel-ubuntu-latest`) with
  `twine upload`.
  - `praevis_thetadata-0.1.0b1-cp310-abi3-win_amd64.whl`;
  - `praevis_thetadata-0.1.0b1-cp310-abi3-manylinux_2_28_x86_64.whl`.
- **No sdist,** and nothing in CI uploads.
- **The token** comes from the environment (`TWINE_USERNAME=__token__`,
  `TWINE_PASSWORD`). It is never in argv, logs or shell history.
- **Check the files before uploading** (`twine check`). A PyPI version can
  be yanked but never replaced: a file name, once uploaded, can never be
  uploaded again with different contents.

**After publishing:**
1. **Tag:** an annotated tag `v0.1.0-beta.1` on the published commit.
2. **GitHub release:** from the [draft](release-draft-0.1.0-beta.1.md),
   marked as a prerelease. Attach the same two wheels as the alternative
   to PyPI.
3. **Checks on Windows and Linux:**
   - `cargo install praevis-thetadata-cli --version 0.1.0-beta.1 --locked`
     prints the version;
   - the crates.io-only consumers build;
   - the downloaded `.crate` hashes match the registry;
   - docs.rs builds;
   - `pip install --pre praevis-thetadata` from PyPI into a clean venv
     resolves `0.1.0b1` and imports, with `__version__` `0.1.0-beta.1`. The
     PyPI files' SHA-256 matches the CI artifacts;
   - `pip install` of each attached GitHub release wheel does the same.
4. **Records:** a "Publication record: 0.1.0-beta.1" section here; the
   CHANGELOG section dated; the beta.1 row of `releases.md` marked
   released.

## Install and build outside the workspace (beta.1 record, 2026-11-11)

What CI proves on every change, on Windows and Linux. Nothing is published,
and no token is read.

**Rust (the packaging rehearsal, `tools/staging_registry.py`):**
- **Each published crate is packaged and built in isolation** (`cargo package`).
  The crates are auth, core, proto, arrow, client, cli and stream.
- **They are staged** in a local registry in publication order.
- **Every archive is inspected:** file lists, SHA-256, license files and
  forbidden inputs.
- **Seven consumer crates** (`tools/release-consumers`) are copied outside
  the workspace, then built, run and tested against the staged archives only:
  - proto, core, auth and auth with the native store;
  - arrow, client and stream.
- **The client consumer covers the frozen client surface** (added for
  beta.1):
  - compiled: generated endpoints through `query`/`query_with`,
    `job`/`job_with`, `collect`/`unify`, `RequestOptions`,
    `SchedulerPolicy`/`Tier` and `to_parquet`;
  - run offline: 100 endpoints, the job planner and the tier limits.
- **`cargo install praevis-thetadata-cli`** works from the staged registry.
- **The default auth and client consumers** resolve no native credential-store
  packages.
- **The minimum supported Rust version:** `cargo +1.88 check --workspace
  --all-targets` runs on Linux (added for beta.1). Before this, 1.88 was
  checked only by hand.

**Python (the "Python package" job):**
- **The abi3 wheel is built:** `manylinux_2_28` on Linux, and win_amd64.
- **It is installed into a clean virtual environment** with no other
  packages. It imports with the workspace version and 100 endpoints, and
  `describe()` builds a wire query and its job plan offline (added for
  beta.1).
- **The installed wheel runs the offline test suite and the D.2 gates.**

**After each publication, by hand** (recorded per release below): crates.io-only
consumers, `.crate` hashes against the index, docs.rs, and `pip install` of the
released wheels from the release URL on Windows and on Linux x86_64.

**Not covered:**
- macOS, and ARM wheels: not supported, and not built;
- a PyPI install, before publication: from beta.1 the wheels go to PyPI by
  hand, and the post-publication checks install from it;
- Python versions: the wheel declares Python ≥ 3.10, but CI tests 3.12 only.
  **Closed 2026-11-12:** a matrix job installs the same wheel into a clean
  environment and runs the package tests on 3.10, 3.11, 3.12 and 3.13, on
  both platforms.

## Publication record: 0.1.0-alpha.3

**Published 2026-11-08,** approved by the user the same day (decision A on
item 8: published with it open). The owner ran `cargo publish` locally on
Windows from clean `main` at
`7402533404ad7fb91be751d9320910f802ada055` (#124). The token was never in
argv or logs.

**Order:** proto, core, auth, arrow, client, cli, stream. Each upload exited
0, and cargo waited for the index before the next. All seven registry
checksums match the local `.crate` files. None is yanked. The publisher is
`joey-huckabee`.

| Crate | `.crate` SHA-256 (registry = local = downloaded) |
| --- | --- |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0-alpha.3) | `2aa08851c418e7798d16b4e76cee5518fdf9440dfd27a34bca6dfe46a2b29295` |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0-alpha.3) | `d87d79e9cddaf302b1636c13a6796d09b8b5217dceadf69137f97c83ad0f5033` |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0-alpha.3) | `dca696c193f1f4d089346883f39746bb5065e207cddf3c41c475db78a6cbced0` |
| [`praevis-thetadata-arrow`](https://crates.io/crates/praevis-thetadata-arrow/0.1.0-alpha.3) (**new**) | `56504d88baeb343ca2858c71df3c82ed1e12b80467d41fcf5d95eceb8b5fde64` |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0-alpha.3) | `9d84a8e68dcc8746ec18da56a3ea7a011f10c7b95fd5a8d1f453e97826b04597` |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0-alpha.3) | `7d0c2f2fbc5d7546b34c7f98535f731c6451408407c279ead5f4d561e09cdb86` |
| [`praevis-thetadata-stream`](https://crates.io/crates/praevis-thetadata-stream/0.1.0-alpha.3) (**new**) | `81c730c5fe178bd6997f0aa1055e68373a167055ba2bc9a4fd036ad0710561c6` |

`praevis-thetadata-py` is not published.

**Tag and release:**
- **Tag:** annotated `v0.1.0-alpha.3`, tag object `8f457308db47`, pointing
  to `7402533`.
- **Release:** the
  [GitHub pre-release](https://github.com/Praevis-Quant/praevis-thetadata/releases/tag/v0.1.0-alpha.3),
  its body taken from the [release draft](release-draft-0.1.0-alpha.3.md).
- **Not on PyPI.**
- **Assets:** the wheels from CI run 42450063300 on `7402533`, a run that
  passed and smoke-imported each wheel in a clean environment:

| Asset | SHA-256 |
| --- | --- |
| `praevis_thetadata-0.1.0a3-cp310-abi3-manylinux_2_28_x86_64.whl` | `a0ee5f5a827052b80c1144dcae7ffb31c1cc18d26a6ffc840656383e3d199c06` |
| `praevis_thetadata-0.1.0a3-cp310-abi3-win_amd64.whl` | `e3251ab30c2389adecf126d6c8ce634b2c5a1315b8ff9d0ca555df8c0ce6bd0e` |

**Post-publication checks, Windows (owner):**
- `cargo install praevis-thetadata-cli --version 0.1.0-alpha.3 --locked`
  printed `praevis-thetadata 0.1.0-alpha.3`.
- `pip install` of the win_amd64 wheel from the release URL into a clean
  venv imported it: `__version__` `0.1.0-alpha.3`, 81 vendor-named methods.

**Post-publication checks, Linux (the agent's sandbox, aarch64, 2026-11-08):**
- **The CLI:** `cargo install praevis-thetadata-cli --version 0.1.0-alpha.3
  --locked` from crates.io built and printed `praevis-thetadata
  0.1.0-alpha.3`.
- **The crates:** all seven `.crate` files downloaded from crates.io match
  the SHA-256 values above and the crates.io index, and none is yanked.
- **Crates.io-only consumers:** copies of `tools/release-consumers` with
  the staging registry removed built and ran:
  - `proto` (100 RPCs), `core`, `auth`, `auth-store` (native store) and
    `client`;
  - the new **`arrow`** (an exact decimal and a typed all-null column) and
    **`stream`** (a parsed quote).

  The default `auth` and `client` pull no keyring or D-Bus packages.
- **The Linux wheel, inspected** (the sandbox is aarch64, so it was
  installed on x86_64 by the owner; see below):
  - the release asset matches its SHA-256 and is byte-identical to the CI
    artifact of run 42450063300, which installed and imported this exact
    file in a clean environment;
  - its tag is `cp310-abi3-manylinux_2_28_x86_64` (version `0.1.0a3`,
    Python ≥ 3.10);
  - its native library needs at most `GLIBC_2.28` and links only libc,
    libm, libpthread, libdl and libgcc_s;
  - it holds no files beyond the package, metadata, licenses and SBOM.

**Post-publication check, Linux x86_64 (owner, WSL Ubuntu, glibc 2.39,
Python 3.12.3):** `pip install` of
`praevis_thetadata-0.1.0a3-cp310-abi3-manylinux_2_28_x86_64.whl` straight
from the release URL into a clean venv imported it: `__version__`
`0.1.0-alpha.3`, 81 vendor-named methods.

**docs.rs:** proto, core, auth, arrow, client and stream built. The CLI has
no documentation build, which is expected: it is a binary-only crate (no
library), as in alpha.2.

## Alpha.3 publication checklist and order (prepared 2026-11-08)

**Executed 2026-11-08** (record above). Kept as the preparation record.
The user runs `cargo publish` locally, with the token never in argv or
logs. Scope: [alpha.3 scope record](releases.md#alpha3-scope-record-2026-11-08).

**Before publishing:**
1. The version-bump PR is merged, with Verify and the packaging rehearsal
   green on Windows and Linux. The rehearsal packages all seven crates,
   stages them in the order below, builds the external consumers and builds
   the abi3 wheels with a smoke import (step c).
2. **Archive review:** the per-package file lists and hashes from the
   rehearsal. Check the LICENSE and NOTICE copies (plus `LICENSE.upstream`
   in proto), and that there are no `artifacts/`, captures, `.env` files,
   keys or report files.
3. The maintainer's final local review on the merged bump commit; then the
   user's explicit approval.

**Publish, in dependency order,** each step waiting until the index serves
the previous crates:

| Wave | Crates | Depends on |
| ---: | --- | --- |
| 1 | `praevis-thetadata-proto`, `praevis-thetadata-core`, `praevis-thetadata-auth` | — |
| 2 | `praevis-thetadata-arrow` (**new**) | core, proto |
| 3 | `praevis-thetadata-client` | auth, arrow, core, proto |
| 4 | `praevis-thetadata-cli`, `praevis-thetadata-stream` (**new**) | auth; none (the client is only a stream dev-dependency) |

`praevis-thetadata-py` is **not** published (`publish = false`).

**After publishing:**
1. Annotated tag `v0.1.0-alpha.3` on the published commit.
2. A GitHub release from the prepared draft (step d), with the Windows and
   Linux abi3 wheels from the rehearsal attached as assets. **Not on PyPI.**
3. **Checks on Windows and Linux:**
   - `cargo install praevis-thetadata-cli --version 0.1.0-alpha.3 --locked`
     prints the version;
   - the crates.io-only consumers build;
   - the downloaded `.crate` hashes match the registry;
   - docs.rs builds, including the two new crates;
   - `pip install` of the attached wheel imports.
4. Record all of this in a "Publication record: 0.1.0-alpha.3" section
   here, and date the CHANGELOG section.

## Publication record: 0.1.0-alpha.2

The Coordinator published from a clean `main` at `47ef74e7cd11` (#37) on Windows,
following the approved [release procedure](releases.md#alpha2-release-procedure-pending-approval).
The order was auth, core, proto, client, then CLI. Every upload exited 0, and
Cargo waited for index availability each time. The annotated tag
`v0.1.0-alpha.2` (tag object `ae1d4b7`) points to that commit. The crates.io
version API lists `joey-huckabee` as publisher, and none of the versions is
yanked. Each archive's `.cargo_vcs_info.json` names `47ef74e7cd11` and a clean
tree.

| Package | crates.io SHA-256 | Bytes | Published (UTC) | docs.rs |
| --- | --- | ---: | --- | --- |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0-alpha.2) | `e0bba436bc667072c3f3423f20a00c91f28e26bb540e5943c333520a36bd96d4` | 29381 | 2026-11-03 05:23:36 | Built; [docs](https://docs.rs/praevis-thetadata-auth/0.1.0-alpha.2) include `SessionStore` (built with `native-store`) |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0-alpha.2) | `21deb38185b3cd49654c1294bc60c76f48af800241ceeed50ba1085d47fb1734` | 14250 | 2026-11-03 05:23:41 | Built; [docs](https://docs.rs/praevis-thetadata-core/0.1.0-alpha.2) |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0-alpha.2) | `d69fb46fda1bf0c150553c1661bf3d3b5bac0e6c00b22557cdf299d00520db9c` | 23332 | 2026-11-03 05:24:09 | Built; [docs](https://docs.rs/praevis-thetadata-proto/0.1.0-alpha.2) |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0-alpha.2) | `18c3c7d105e4e448e9cea7f9cb2dd15cd6b9a8415ec907d352894fc8ccacced1` | 61448 | 2026-11-03 05:25:03 | Built; [docs](https://docs.rs/praevis-thetadata-client/0.1.0-alpha.2) |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0-alpha.2) | `914d63e2defc3ec904b08d608582a42722a242d47954ba474c687d7defd1451a` | 31443 | 2026-11-03 05:25:54 | Not applicable: binary-only package ("is not a library"); docs.rs build itself succeeded |

**Before publishing:**
- The packaging rehearsal for the bump PR passed on Windows and Linux.
- Offline replay on `47ef74e` (procedure step 3, no credentials) exited 0 for
  `prod-aapl-alpha1-002`, `prod-aapl-range-a2-001`, `prod-msft-a2-001` and
  `prod-nvda-split-a2-001`, with `matches: true`.
- Each semantic SHA-256 was identical across numeric, Table and raw replay, and
  equal to its [recorded value](research/live-observations.md#alpha2-prod-service-semantics-runs-2026-11-02).
  The compiled source SHA-256 prefix was `0cb4ebc71638`.
- So the post-#29 decoder reproduces the PROD values the earlier build captured.

**Windows (Coordinator, 2026-11-03):**
- `cargo install praevis-thetadata-cli --version 0.1.0-alpha.2 --locked` into a
  temporary root printed `0.1.0-alpha.2`.
- `auth status` read the existing default record: `persisted: true`, Windows
  Credential Manager, `not_checked`.
- The temporary root was removed.

**Linux (crates.io only, no workspace or path dependencies, 2026-11-03):**
- The five `.crate` files downloaded from `static.crates.io` match the registry
  SHA-256 values and sizes above.
- `cargo install` into a temporary root succeeded. `--version` prints
  `0.1.0-alpha.2`, and `auth --help` lists `--save`.
- The published binary's lifecycle, run in a disposable keyring against a
  synthetic local identity server:
  - `auth` gives `persisted: false`, and `status` exits 3;
  - `auth --save` gives `persisted: true` in Linux Secret Service;
  - `status` shows `persisted: true`, target
    `praevis.thetadata.auth.v1:STAGE:published-check`, `not_checked`;
  - `logout` gives `removed: true`, and `status` then exits 3.
- The `tools/release-consumers` set, with crates.io as the only source,
  resolved `0.1.0-alpha.2` and built and ran:
  - `auth-consumer` (default features): no keyring/D-Bus packages;
  - `auth-store-consumer` (`native-store`): `keyring`, `dbus`,
    `dbus-secret-service` and `libdbus-sys`, through the feature only; the
    identity check passes;
  - `core-consumer`: README values;
  - `proto-consumer`: 100 RPCs;
  - `client-consumer`: no keyring/D-Bus packages; typed request validation
    passes.

The published CLI description now says persistence is opt-in, which closes
the alpha.1 follow-up below.

**docs.rs:** the public queue was backlogged ("too long"), so the builds ran
about 2.5 hours after publication. They were confirmed at 07:47 UTC on
2026-11-03: auth, core, proto and client are documented, and auth includes
`SessionStore`. The CLI is binary-only, as for alpha.1.

## Publication record: 0.1.0-alpha.1

The maintainer published from `main` at `0d3ea724a88b` (#26), in wave order:
auth, core, proto, then client, then CLI. Every upload exited 0, and Cargo
waited for index availability each time. The annotated tag `v0.1.0-alpha.1`
(tag object `4c008cebb81c`) points to that commit. The crates.io version API
lists `joey-huckabee` as publisher, and none of the versions is yanked.

| Package | crates.io SHA-256 | Bytes | Published (UTC) | docs.rs |
| --- | --- | ---: | --- | --- |
| [`praevis-thetadata-auth`](https://crates.io/crates/praevis-thetadata-auth/0.1.0-alpha.1) | `254443a3fc08fef752d2f0e124ad3dc855ae9bccdf0d73d0efe11b9d93da8874` | 29381 | 2026-11-02 02:37:44 | Built; [docs](https://docs.rs/praevis-thetadata-auth/0.1.0-alpha.1) include `SessionStore` (built with `native-store`) |
| [`praevis-thetadata-core`](https://crates.io/crates/praevis-thetadata-core/0.1.0-alpha.1) | `38b53065e424baf52f431ddf9054f73ac6d8127730127d97b7aed7e55af14fb4` | 12992 | 2026-11-02 02:38:07 | Built; [docs](https://docs.rs/praevis-thetadata-core/0.1.0-alpha.1) |
| [`praevis-thetadata-proto`](https://crates.io/crates/praevis-thetadata-proto/0.1.0-alpha.1) | `1d3ab38f805df728146e633ed3ca1a9d858419009a5f6bc318635112caa54254` | 23333 | 2026-11-02 02:38:50 | Built; [docs](https://docs.rs/praevis-thetadata-proto/0.1.0-alpha.1) |
| [`praevis-thetadata-client`](https://crates.io/crates/praevis-thetadata-client/0.1.0-alpha.1) | `142dfae9f8da15a0545f9e5716e182861a1c6b389afb115b6afec8c0b2e19d8b` | 53187 | 2026-11-02 02:39:33 | Built; [docs](https://docs.rs/praevis-thetadata-client/0.1.0-alpha.1) |
| [`praevis-thetadata-cli`](https://crates.io/crates/praevis-thetadata-cli/0.1.0-alpha.1) | `c171d3123da4de430172d5364e06763ed6bfbc64235cd01ed7625217be91a9ca` | 31433 | 2026-11-02 02:39:42 | Not applicable: binary-only package ("is not a library"); docs.rs build itself succeeded |

The archives were built by `cargo publish` from the git checkout, so they
include `.cargo_vcs_info.json` and differ in hash from the earlier rehearsal
copies (see below). The hashes above are the registry's.

**Windows (maintainer, 2026-11-01):**
- `cargo install praevis-thetadata-cli --version 0.1.0-alpha.1 --locked`
  into a temporary root succeeded, and `--version` printed `0.1.0-alpha.1`.
- `auth status --json` read the user's existing default PROD record, saved on
  2026-10-04 by a pre-release build: exit 0, `persisted: true`,
  `validity: "not_checked"`. Saved v1 records therefore carry over to the
  published build.

**Linux (crates.io only, no workspace or path dependencies, 2026-11-02):**
- The same `cargo install` into a temporary root succeeded; `--version`
  prints `0.1.0-alpha.1`, and `auth --help` lists `--save`.
- The published binary's lifecycle, run in a disposable keyring against a
  synthetic local identity server:
  - `auth` gives `persisted: false`;
  - `status` exits 3;
  - `auth --save` gives `persisted: true` in Linux Secret Service;
  - `status` shows `persisted: true`, target
    `praevis.thetadata.auth.v1:STAGE:published-check`, `not_checked`;
  - `logout` gives `removed: true`, and `status` then exits 3.
- Fresh consumer crates, the `tools/release-consumers` set with crates.io as
  the only source, built, ran and tested against the published packages:
  - `auth-consumer` (default features): 0 keyring/D-Bus packages;
  - `auth-store-consumer` (`native-store`): 3 keyring/D-Bus packages, through
    the feature only; the identity check passes;
  - `core-consumer`: README values;
  - `proto-consumer`: 100 RPCs;
  - `client-consumer`: 0 keyring/D-Bus packages; typed request validation
    passes.
- The downloaded `.crate` files match the registry SHA-256 values and sizes
  above.

**Owners (public crates.io API, 2026-11-02):** each of the five crates has a
single owner, user `joey-huckabee`. **Recommendation:** add a backup owner
(a second trusted account or a GitHub team, `cargo owner --add <login|github:org:team> <crate>`)
for continuity. The owner chooses who.

**Follow-up for alpha.2 (done in #28, ships with the next release):** the
published alpha.1 CLI description still says "with native Windows/Linux session
storage". Since ADR-0020, persistence is opt-in (`auth --save`). The manifest
now says so; published metadata changes only with a new version.


The [versioned release milestones](releases.md) define scope and exit gates;
this document supplies the alpha.1 packaging/publication work. The manual live
capture/replay example is checkout-only and feature-gated: explicitly exclude
it from archives or make its fixture/provenance inputs self-contained. Never
include `artifacts/live` or credential files in a package.

Publish useful, clearly experimental `0.1.0-alpha.1` packages containing the
existing implementation and honest support boundaries. Empty name reservations
are unnecessary for this active project. The [crates.io policy update](https://blog.rust-lang.org/2023/09/22/crates-io-usage-policy-rfc/)
adopted restrictions on prolonged name squatting without functionality, purpose
or significant repository development. See the [policy text](https://github.com/rust-lang/rfcs/blob/master/text/3463-crates-io-policy-update.md).
Names are first come, first served; availability checks do not reserve them.

## Readiness observations

**Selected names:** use the [praevis-thetadata family](project-naming.md) below.
Repeat registry availability checks immediately before publication.
The root manifest is a virtual workspace; `praevis-thetadata` is not a sixth package.
`apps/praevis-thetadata-cli` is a separate binary package whose current executable is
`praevis-thetadata`. Its own README and explicit manifest metadata distinguish that install
surface from the libraries and repository overview.

Earlier lookups on 2026-10-04 returned HTTP 404 for the former `thetadata-auth`,
`thetadata-core`, `thetadata-proto`, `thetadata-client` and `thetadata-cli` names.
Those results do not establish availability of the renamed packages below.
Do not create speculative umbrella or future PyO3 packages just to claim names.

| Package | Useful initial contents | Publication order / dependency |
| --- | --- | --- |
| `praevis-thetadata-auth` | Explicit HTTP authentication, sessions, native persistence | First wave; independent |
| `praevis-thetadata-core` | Exact values, tables and validated numeric batches | First wave; independent |
| `praevis-thetadata-proto` | Checked-in descriptor and generated bindings for 100 RPCs (Python 1.0.17) | First wave; independent |
| `praevis-thetadata-client` | Raw RPC foundations and experimental typed EOD path | After auth/core/proto resolve from the registry |
| `praevis-thetadata-cli` | Working `praevis-thetadata auth`, local status and logout | After auth resolves from the registry |

Cargo's default-registry token entry exists in the local `credentials.toml`;
no environment token override was present. Its value was never printed or
copied into the repository. A read-only authenticated `/api/v1/me` request
returned HTTP 403. **Credential presence is confirmed; validity, identity,
expiry and publish permissions are not confirmed.** A scoped token can be
inappropriate for that endpoint, so the response alone does not prove an
invalid token. Review its account, expiry and crate-creation/publish scope in
the owner's crates.io token settings before publication. Do not ask for the
token in chat. A successful package dry run will not establish publish rights.

## Preparation work

### Local package inspection (2026-10-04)

`cargo package --list --allow-dirty --offline -p <package>` succeeded for all five
packages. This lists candidates; it does not build/verify distributable archives.

| Package | Package README | License/NOTICE in candidate listing | Remaining blocker |
| --- | --- | --- | --- |
| Auth | Missing | Missing | Public metadata, attribution files and standalone consumer verification |
| Core | Missing | Missing | Public metadata, attribution files and standalone consumer verification |
| Proto | Missing | `LICENSE.upstream` only | Project license/NOTICE, public metadata and standalone build verification |
| Client | Missing | Missing | Metadata/attribution, sibling descriptor and internal benchmark/manual-runner inputs |
| CLI | Present; explicitly selected in manifest | Missing | Attribution files, registry dependency versions and standalone install verification |

An actual offline CLI packaging attempt failed because `praevis-thetadata-auth` has no
registry version requirement. Adding a version alone would not make an unpublished
dependency resolvable. Set the release versions for the selected name family and prepare the first-wave
archives before verifying dependent archives against an isolated staging registry
or published, approved dependencies. `publish = false` remains in place. No
registry credentials were read and no package was uploaded during this inspection.

### Metadata, licenses and versions (alpha.1 PR A, 2026-11-01)

All five packages are `0.1.0-alpha.1`, versioned together and independently
of the Python compatibility baseline (`source_version` 1.0.17). Internal
dependencies carry exact registry requirements (`=0.1.0-alpha.1`) next to
their workspace paths. `rust-version = "1.88"` is verified with
`cargo +1.88 check --workspace --all-targets --locked` and
`cargo +1.88 test --workspace --locked` (62 passed); the locked tonic 0.14 and
ICU 2.x dependencies require 1.88. Each package has a description, a README,
docs.rs documentation, keywords and categories, an explicit supported-platform
statement, and an independence/experimental/no-full-parity note. Library
READMEs are also the crate-level docs, so their examples compile as doctests.
Byte-identical `LICENSE` and `NOTICE` copies sit in every package directory,
and `tools/check_repository.py` fails if a copy drifts from the root file;
proto also carries `LICENSE.upstream`. `publish = false` remains.

| Package | README | LICENSE / NOTICE in `cargo package --list` | Remaining before staging rehearsal |
| --- | --- | --- | --- |
| Auth | Added | Yes / yes | Extracted-archive consumer build |
| Core | Added | Yes / yes | Extracted-archive consumer build |
| Proto | Added | Yes / yes, plus `LICENSE.upstream` | Extracted-archive consumer build |
| Client | Added | Yes / yes | Resolved in part B: descriptor taken from the proto build dependency; examples excluded |
| CLI | Updated | Yes / yes | Resolved in part B: verified and installed from the staging registry |

### Archive staging rehearsal (alpha.1 part B, 2026-11-01)

`python tools/staging_registry.py` rehearses publication without uploading
anything or reading a token:

1. It packages wave 1 (auth, core, proto) with `cargo package --locked`, which
   builds each archive from its extracted contents.
2. It stages those archives in a fresh local alternative registry (a git index
   plus `file://` downloads).
3. It packages wave 2 (client, CLI), resolving wave 1 **from that registry**
   through `[patch.crates-io]`, and stages it too.
4. It copies the consumer crates in
   [`tools/release-consumers`](../tools/release-consumers/README.md) to a
   temporary directory outside the workspace, then builds, runs and tests them
   against the staged archives only.
5. It installs the CLI from the registry with `cargo install` and runs it.

Packaging runs in a copy of the tracked files, so this checkout's lockfile is
never edited.

Every archive is checked for `LICENSE`, `NOTICE`, `README.md` and `Cargo.toml`
(plus proto's `LICENSE.upstream`), and for the absence of credentials, `.env`
files, `artifacts/`, wheels and ZIPs. The CI job "Packaging rehearsal" runs the
same script on **Ubuntu and Windows** and uploads `report.json` and the logs.

Changes needed to make the archives self-contained:

- **Client build script:** it now takes the descriptor from
  `praevis_thetadata_proto::FILE_DESCRIPTOR_SET` through a build dependency,
  instead of reading `../praevis-thetadata-proto/schema/thetadata.bin`.
- **Examples:** `examples/` is excluded from the client archive. The EOD
  benchmark and the feature-gated `live_eod` runner include sibling sources,
  the workspace lockfile and live-capture paths, so they stay checkout-only;
  Cargo drops their targets from the published manifest. Tests remain, because
  they need only packaged files.
- **Staging index:** the rehearsal surfaced and fixed a bug in the generator.
  Features using `dep:` syntax must sit in the index's `features2`, or
  `native-store` cannot activate the optional `keyring` dependency.

Linux rehearsal at the publish-enable commit. These hashes replace those recorded in part B: the `publish` setting and the README install sections changed every archive. Archives are
byte-deterministic for identical contents: no VCS info is embedded, and core
and proto hashed identically across runs.

| Wave | Archive | Bytes | SHA-256 | Reviewed file list |
| --- | --- | ---: | --- | --- |
| 1 | `praevis-thetadata-auth-0.1.0-alpha.1.crate` | 29269 | `246f70bae29d1f0481e3fe49ec12a97f58dcf710295f2df1d94d984b08ffe7ae` | `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `NOTICE`, `README.md`, `src/lib.rs`, `src/store.rs`, `src/tests.rs` |
| 1 | `praevis-thetadata-core-0.1.0-alpha.1.crate` | 12885 | `1702de2f3283c82571bffd915e5029f1e642526ae9328527ee89bf2897d9407b` | `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `NOTICE`, `README.md`, `src/batch.rs`, `src/lib.rs` |
| 1 | `praevis-thetadata-proto-0.1.0-alpha.1.crate` | 23217 | `16f7189a2b8065b1fb51221e6e52b7d27bee2ef7a8f23d4f0d11677967219ea2` | `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `LICENSE.upstream`, `NOTICE`, `README.md`, `build.rs`, `schema/manifest.json`, `schema/thetadata.bin`, `src/lib.rs` |
| 2 | `praevis-thetadata-client-0.1.0-alpha.1.crate` | 53101 | `9e3826b8e7288b8350dfdd180c3a498a6ba62b36e2969b2e2d95200832931662` | `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `NOTICE`, `README.md`, `build.rs`, `src/bounded.rs`, `src/decode.rs`, `src/envelope.rs`, `src/eod.rs`, `src/framing.rs`, `src/lib.rs`, `tests/eod_contracts.rs`, `tests/eod_fixture.rs`, `tests/eod_observed_shape.rs`, `tests/eod_typed.rs`, `tests/support/mod.rs` |
| 2 | `praevis-thetadata-cli-0.1.0-alpha.1.crate` | 31367 | `69aa95aa9f04bd9b6ada22083598e241c011f3f3a0569336ac629a7feaf433bd` | `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `NOTICE`, `README.md`, `src/main.rs`, `tests/no_save.rs`, `tests/persistence.rs`, `tests/startup.rs` |

| Consumer (outside the workspace) | Result |
| --- | --- |
| `auth-consumer` (default features) | Builds, runs and tests; README in-memory example compiles; **no** keyring/D-Bus packages resolved |
| `auth-store-consumer` (`native-store`) | README store example compiles; identity `praevis.thetadata.auth.v1:STAGE:release-consumer`; resolves dbus, dbus-secret-service, keyring only through the feature |
| `core-consumer` | README example asserts pass (`123.45`, RFC 3339 epoch) |
| `proto-consumer` | Packaged descriptor has 100 RPCs; `ZonedDateTime` round-trips |
| `client-consumer` | README EOD example compiles; typed request validation runs; **no** keyring/D-Bus packages resolved |
| `cargo install praevis-thetadata-cli` from the staging registry | Installs; `--version` reports `0.1.0-alpha.1`; `auth --help` lists `--save` |

With `publish = false`, Cargo refused `cargo publish --dry-run`, so the
rehearsal used `cargo package` and the staging registry. Now that publishing is
enabled, the owner can also run `cargo publish --dry-run --locked -p <package>`
for wave 1 immediately before publishing. Dependent packages still need their
dependencies published first.

### Remaining before publication (owner decisions)

1. **Token and owners:** review the crates.io account, the token's scope
   (crate creation and publish for these five names only) and its expiry, in
   crates.io settings, through Cargo's credential provider. Never put the
   token on a command line or in a file in the repository. Choose a backup
   owner or team.
2. **Name availability:** recheck all five `praevis-thetadata-*` names
   immediately before publishing. A check does not reserve a name.
3. **Publication approval:** approve these exact archives. Then set
   `publish = true` (or a crates.io-only list) in a reviewed change, publish
   auth, core and proto, wait for registry visibility, and publish client,
   then CLI. Record package URLs, hashes and a release tag. No workflow
   publishes automatically.
4. **Optional live check:** the manually recorded PROD auth and small EOD
   result for the alpha.1 exit gate in [releases.md](releases.md) is owned by
   the account holder.

### Work to close

1. Choose and review the exact version and scope of each initial package.
   Keep the Rust release version separate from Python compatibility version
   `source_version` in the protocol manifest. Describe this as an independent
   Rust project; do not imply vendor endorsement or full Python parity.
2. Add descriptions, repository/documentation links, package README files,
   appropriate categories/keywords and an explicit supported-platform statement.
   Preserve Apache-2.0, NOTICE and upstream attribution in the actual archives.
   Verify native keyring prerequisites for auth/CLI and normal builds without
   Python or protoc.
3. Give every workspace path dependency a registry version requirement. Change
   publication settings deliberately per package. The client build script reads
   the sibling proto descriptor today: remove that outside-package dependency,
   for example by consuming the proto crate's descriptor through a build
   dependency. Validate generated helpers from an extracted archive.
4. Make archive contents self-contained. The internal EOD benchmark references
   sibling source files and the workspace lockfile; explicitly exclude internal
   benchmark targets/assets from releases or reorganize their packaging. Do not
   remove source files needed by included tests/examples. Review
   `cargo package --list` and inspect each archive for secrets, local research
   archives, artifacts and missing license/build inputs.
5. Run Windows/Ubuntu checks and consumer builds from extracted archives, outside
   this workspace. First-wave crates can be checked with
   `cargo publish --dry-run --locked -p <package>`. Dependent-crate dry runs need
   published dependencies or a documented local-registry staging rehearsal;
   do not mistake workspace path resolution for registry readiness.
6. Prepare a release PR with exact package lists, versions, archive hashes,
   metadata, verification results and dependency order. Confirm the intended
   crates.io owner account and organizational backup owner/team. Review the
   existing token locally and replace it only if required, using Cargo's
   credential provider rather than a command-line token or committed file.
7. Obtain approval for those concrete public artifacts, then publish first-wave
   crates, wait for registry visibility, and publish dependent crates. Verify
   clean consumer installs and documentation. Record owners, release/tag and
   package URLs; retain the original package files and hashes. No scheduled or
   PR workflow should publish these first releases automatically.

Publication is a public release, not a reversible branch experiment. Cargo's
[publishing guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
explains archive verification and registry version immutability. A yank is not
a replacement for reviewing contents before uploading. Use the
[registry authentication guide](https://doc.rust-lang.org/cargo/reference/registry-authentication.html)
for credential-provider configuration.
