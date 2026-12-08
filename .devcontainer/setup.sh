#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Provision the dev container so `bash scripts/gate.sh` runs as is.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

toolchain="1.98.0"
msrv="$(grep -m1 '^rust-version' Cargo.toml | grep -oE '[0-9]+\.[0-9]+(\.[0-9]+)?')"
rustup toolchain install "$toolchain" "$msrv" --profile minimal \
  --component rustfmt,clippy
rustup target add --toolchain "$toolchain" \
  thumbv7em-none-eabihf aarch64-unknown-none riscv32imac-unknown-none-elf
rustup toolchain install nightly --profile minimal
cargo install --locked rust-code-analysis-cli --version 0.0.25
cargo install --locked cargo-fuzz
cargo run -q -p oxml-conformance --bin download
echo "ready: bash scripts/gate.sh"
