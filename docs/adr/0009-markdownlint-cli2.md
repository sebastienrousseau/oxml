<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# 0009. Lint Markdown with markdownlint-cli2

**Status:** Accepted. **Date:** 2026-12-02. **Deciders:** maintainer.

## Context

The portfolio standard asks for CI docs-linting at L2 (category 8 of
the compliance matrix). This repository checked its Markdown's links,
the two READMEs' sameness and its `rust` code blocks, but not its
structure, so a broken heading, an unlabelled code fence or a mixed
list style went unnoticed. The first run found 33 issues in 15 files:
unlabelled fences in `docs/`, missing or doubled blank lines around
README headings, a bare URL and a heading without a blank line in
`conformance/README.md`, a code span with a leading space in the
changelog, and release notes mixing `*` and `-` bullets.

## Options considered

1. A Markdown checker written in this repository.
2. markdownlint-cli2, the command-line front end of markdownlint.
3. rumdl, a Rust port of the markdownlint rules.

## Decision

Option 2, approved by name by the maintainer on 2026-12-02. CI runs it
through `DavidAnson/markdownlint-cli2-action`, pinned by commit SHA;
`scripts/gate.sh` and `make markdown` run the same version with `npx`.
Rules and their exceptions live in `.markdownlint-cli2.jsonc`, and each
exception names the convention that requires it (the README template,
Keep a Changelog, the release notes format).

## Dependency record (AGENTS.md §11.2)

- **What it is:** a CI and development tool. Nothing is added to the
  crates, their `Cargo.lock` or their dependency tree.
- **Publisher:** David Anson, sole npm maintainer of `markdownlint`,
  `markdownlint-cli2` and the action (MIT).
- **What it brings:** markdownlint-cli2 0.24.2 depends on nine npm
  packages directly (`markdownlint`, `markdown-it`, `globby`,
  `js-yaml`, `micromatch`, `smol-toml`, `jsonc-parser`, `jsonpointer`,
  the default formatter), run only inside CI and the local gate.
- **Advisory history:** the GitHub Advisory Database listed no advisory
  for `markdownlint-cli2`, `markdownlint` or the action on 2026-12-02.
- **Why not in-house:** a correct CommonMark parser is most of the
  work, and the rules are an established vocabulary contributors know.

## Consequences

Markdown is held to one rule set in CI and locally. A new rule
exception is a reviewed change to the configuration file, with its
reason, never an inline suppression.
