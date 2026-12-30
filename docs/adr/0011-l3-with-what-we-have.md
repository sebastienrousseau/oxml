<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# 0011. Meet L3 with what the repository already has

- **Status:** Proposed; accepted when the maintainer merges it
- **Date:** 2026-12-30
- **Deciders:** maintainer

## Context

The maintainer asked for oxml and its satellites to meet L3 of the
portfolio standard. The same standard allows no new dependency without
approval by name. oxml already had most of L3: the conformance ratchet,
fuzz replay, a feature powerset, signed tags, provenance and an SBOM.
Its API breakage report could not fail, its builds were not compared,
and its development container installed features and unpinned tools.

## Decision

- **`docs/` is the documentation root.** It was `doc/`; the family plan's
  decision D16 moves every member in the same release.
- **An API break must be announced.** `scripts/check-api.sh` runs
  `cargo-semver-checks`, already in use, and fails when it finds a break
  and the newest CHANGELOG section does not say **Breaking**. Before
  1.0 a release may still break; it may no longer do so silently. This
  replaces the report that carried on after an error.
- **Reproducibility is measured.** `scripts/reproducible.sh` packages
  the crate in two directories and compares the bytes.
- **The development container is one Dockerfile** on a base image pinned
  by digest, with no features. CI builds it, holds its opening to a
  minute and runs the tests inside.
- **The README is run.** `scripts/test-readme-snippets.py` builds the
  Install section's dependency lines and compiles the Quick Start.
- **oxml ships no program,** so it has no binary, manpage, completion or
  distribution package. oxml-cli, oxml-lsp and oxml-mcp do.

## Consequences

A pull request that breaks the API needs a CHANGELOG line before it can
merge. An OpenSSF Scorecard of 9 stays out of reach while one person
maintains the project: two of its checks need a second reviewer.
