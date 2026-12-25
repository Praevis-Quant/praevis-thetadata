# ThetaData Python 1.0.19 update

Joey approved targeting 1.0.19 in Praevis 0.2.0 after the Coordinator's
independent artifact and source review. This record covers the upstream
evidence. The tagged v0.1.6 release tracks 1.0.18, which remains the active
baseline until the alignment change lands.
[v0.1.6 protocol manifest](https://github.com/Praevis-Quant/praevis-thetadata/blob/v0.1.6/crates/praevis-thetadata-proto/schema/manifest.json)

## Artifact evidence and reproduction

The comparison uses the published wheels and source distributions. Both wheel
RECORDs verify, and the nine Python modules in each wheel match its source
distribution. The PyPI provenance responses identify the vendor publishing
workflow, with subject hashes matching the wheels. Exact artifact names,
download URLs, SHA-256 values and certificate commits are in the generated
record. [Static delta](python-1.0.19-delta.md) ·
[Machine-readable delta](python-1.0.18-1.0.19-delta.json) ·
[Source inventory](python-1.0.19-inventory.json)

Save the PyPI project JSON, the four files listed in the delta and the two
PyPI integrity responses in a scratch directory. Name the integrity responses
`prov-1.0.18.json` and `prov-1.0.19.json`. With the existing research
requirements installed, the following commands reproduce the evidence in a
clean checkout. The generator checks the artifact digests and wheel RECORD
entries before parsing source. It does not import or execute the vendor package.

```sh
python tools/upstream_delta.py generate --pypi "$scratch/pypi.json" \
  --artifacts "$scratch" --provenance "$scratch" 1.0.18 1.0.19
python tools/upstream_delta.py check
git diff --exit-code
```

An isolated CPython 3.12 installation of the verified 1.0.19 wheel resolved
its declared dependencies, including `grpcio` and `python-dotenv`, and passed
`uv pip check`. This checks packaging metadata. Vendor imports and live
service behaviour were outside this check.

## Source delta

| Surface | 1.0.19 change |
| --- | --- |
| Python lifecycle and deadlines | All 83 RPC wrappers add keyword-only `timeout`. A per-call value overrides the constructor timeout, which inherits from `existing_authorized_client` if omitted. A fresh client has no deadline by default. `close()` closes the instance's gRPC channel. The HTTP login and credential-selection logic are unchanged. |
| Status handling | Existing RPC handlers still map `NOT_FOUND` to `NoDataFoundError` and propagate other gRPC statuses. The new controls add deadline and close-cancellation cases to test. |
| Flat-file requests | Stock and option trade/quote flat-file queries add optional bool `exclusive` at field 2. The wrappers send the field only for true and include the argument in the no-data diagnostic. Server-side behaviour is unverified. |
| RPC removals | `GetFutureFlatFileTradeBbo`, `GetFutureFlatFileEod` and `GetFutureFlatFileBbo` and their six request messages were removed. The descriptor goes from 100 to 97 RPCs. These had no upstream Python wrapper. Praevis 0.2.0 will remove the existing generated Rust bindings. |
| Compression | `QueryInfo.response_compression` is optional enum field 7 and `LZ4` is value 2. The upstream wrapper does not set the field, and its decoder still handles only `NONE` and `ZSTD`. |
| Package metadata | `grpcio` now requires at least 1.80.0 and `python-dotenv>=0.21.0` is declared. The upstream Python floor stays at 3.12. |

The recovered descriptor SHA-256 changes from
`35572458782193a20b112e4b62c9179ca380d6f9dfd919b79494de584a3f5a58` to
`45f61a27e132e0d7cbe451e6b7bc2e36684eee472a455538836929fc0891adcf`.

## Implementation and release gates

1. **Evidence and inventory.** Reproduce the adjacent-release comparison and
   keep `close()` in the inventory as a lifecycle method. Isolate a comparator
   installation and check its declared dependencies without live queries.
2. **Protocol and client alignment.** Regenerate against the new descriptor,
   support deadline overrides and inheritance, close each Python handle in
   isolation, and forward `exclusive`. Keep LZ4 negotiation and decoding out
   of the alignment. Use a whole-response deadline per RPC, including each planned part and
   any strike-list request.
   Exercise request signatures, wire presence, cancellation, deadlines before
   headers and between batches, and retry budgets offline and on the emulator.
   Review every drift finding and check the existing compatibility and
   enhancement suites on Linux, Windows and the Python matrix.
3. **Release preparation.** Update the versions, three lockfiles,
   migration notes and release checklist. Require full CI. After merge, the
   Coordinator schedules the pre-release live run and drift review and
   dispatches the Trusted Publishing dry run. Each live session requires the
   Coordinator's scheduling, with one session at a time and Wednesday 09:00 CT
   excluded. The Review Agent then reviews the full repository and code.
   Address the review findings before Joey tags and approves publication.
   [Live runbook](../live-runbook.md) · [Release process](../releasing.md)
