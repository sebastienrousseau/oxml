# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT

CARGO ?= cargo


.PHONY: all check clippy test fmt doc markdown demo clean fuzz-replay

all: fmt check clippy test

check:
	$(CARGO) check --all-targets --all-features

clippy:
	$(CARGO) clippy --all-targets --all-features -- -D warnings

test:
	$(CARGO) test --all-features

fmt:
	$(CARGO) fmt --all -- --check

doc:
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --all-features

markdown: ## Markdown lint (markdownlint-cli2, as CI runs it)
	npx --yes markdownlint-cli2@0.24.2

demo: ## Generate terminal demo GIF using VHS
	vhs .github/demo.tape

clean:
	$(CARGO) clean

fuzz-replay: ## Replay the tracked fuzz seeds, no fuzzer needed
	bash scripts/fuzz-replay.sh
