<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

Everything CI checks can be run locally, and one script runs all of it.

## Set up

- Rust 1.98.0 (the gate's toolchain) and the MSRV, 1.89.0:
  `rustup toolchain install 1.98.0 1.89.0`.
- The `no_std` targets the gate builds:
  `rustup target add --toolchain 1.98.0 thumbv7em-none-eabihf aarch64-unknown-none riscv32imac-unknown-none-elf`.
- Python 3 for the check scripts, Node for the Markdown lint, and
  `rust-code-analysis-cli 0.0.25` for the complexity ratchet.
- The W3C conformance suite, downloaded and verified, never vendored:
  `cargo run -p oxml-conformance --bin download`.

Or open the repository in the [dev container](.devcontainer/): the
compilers and Node are in the image, and
`bash .devcontainer/setup.sh` adds the tools only the gate needs.

## The gate

```console
bash scripts/gate.sh
```

It runs every check CI runs, stops at the first failure, and prints
`all green` at the end. Its steps, in order: policy self-tests,
formatting (crate and fuzz), clippy with `-D warnings`, the test suite
in every feature combination, the fuzz seed replay, the `no_std` builds
and audit, the W3C conformance ratchet, rustdoc with `-D warnings`,
README and Markdown checks, generated doc tests, examples, the published
figures, package claims, the complexity ratchet, SPDX headers, the
dependency baseline, the API breakage check, two builds compared byte
for byte, the README's install and Quick Start, and the MSRV build.

## Single checks

| Check | Command |
| ----- | ------- |
| Format | `cargo fmt --all --check` |
| Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| Tests | `cargo test --workspace --all-features` |
| W3C conformance | `OXML_REQUIRE_SUITE=1 cargo test -p oxml-conformance --release` |
| Fuzz seeds | `bash scripts/fuzz-replay.sh` |
| Complexity | `python3 scripts/check-complexity.py` |
| Documented figures | `python3 scripts/check-figures.py` |
| SPDX headers | `python3 scripts/check-spdx.py` |

## Fuzzing

```console
cargo +nightly fuzz run dtd_grammar -- -max_total_time=300
```

Targets are listed in `fuzz/Cargo.toml`. An input that fails a target
is committed to `fuzz/seeds/<target>/` with its fix, and the gate
replays it from then on.

## Rules

[AGENTS.md](AGENTS.md) has the invariants every change keeps, and
[CONTRIBUTING.md](CONTRIBUTING.md) how to propose one.
