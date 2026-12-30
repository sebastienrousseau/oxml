<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Dependencies

oxml keeps third-party dependencies to the minimum, and the set may only
shrink. `scripts/dependency-gate.py` fails when a crate, GitHub Action,
container image or CI tool appears that is not in
`scripts/dependency-baseline.json`. Removing one always passes; run the
script with `--update` to record the smaller set. A new one needs the
maintainer's approval by name, recorded here.

## Compiled into your program

With default features oxml has no third-party dependency. Each of these
is optional:

| Crate | Feature | Why |
| :--- | :--- | :--- |
| `libm` | `libm` | Floating-point functions for XPath numbers without `std` |
| `tokio` | `async` | `AsyncBufRead`, for the asynchronous streaming reader |
| `tracing` | `tracing` | Diagnostic events |

## Used only to test and measure

| Crate | Why |
| :--- | :--- |
| `proptest` | Property tests |
| `criterion` | Benchmarks |
| `quick-xml`, `roxmltree` | The crates the benchmarks compare against |
| `serde_json` | Not used directly: a floor that keeps two advisories out of the lockfile |
| `sha2` | Checks the W3C suite download in the conformance runner |
