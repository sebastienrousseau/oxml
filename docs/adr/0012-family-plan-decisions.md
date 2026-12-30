<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# 0012. The decisions behind the family plan, in one place

- **Status:** Proposed; accepted when the maintainer merges it
- **Date:** 2026-12-30
- **Deciders:** maintainer

## Context

The [implementation plan](../IMPLEMENTATION-PLAN.md) covers the whole
family and rests on decisions the maintainer took between September and
December 2026. Until now they were recorded only in the plan's own
table. A plan is rewritten at every update, so a reader who asks why
the family has no paid tier, or why no throughput figure is published,
had to trust the latest rewrite. Two are recorded elsewhere already:
markdownlint-cli2 in [ADR 0009](0009-markdownlint-cli2.md) and the
published Scorecard in [ADR 0010](0010-publish-scorecard.md).

## Decision

This record lists the decisions with the date each was taken. It takes
none of its own. The plan's identifiers are kept, and a missing number
is an open question or was never used.

| ID | Date | Decision |
| --- | --- | --- |
| D1 | 2026-12-02 | Every member shares one version and pins its siblings at `=N` |
| D2 | 2026-12-05 | No commercial model: a pure open-source library, no paid tier and no gated feature |
| D3 | 2026-12-05 | C14N, if built, goes in oxml; cryptography goes through `xml-sec` |
| D4 | 2026-12-05 | `oxml-serde` waits until a user asks |
| D5 | 2026-12-05 | The website keeps its theme; effort goes to proof pages |
| D6 | 2026-12-05 | Website analytics only if cookieless and self-hosted, otherwise none |
| D7 | 2026-12-05 | British English |
| D8 | 2026-09 | Mutation lives in the core crate |
| D9 | 2026-09 | serde support, if built, is a separate crate |
| D10 | 2026-09 | No `ns_map!` macro: `compile_with_namespaces` takes a slice |
| D11 | 2026-09 | `*:local` is a labelled extension, not XPath 1.0 |
| D12 | 2026-10-06 | XSLT and XPath 3.1 are not planned |
| D13 | 2026-09 | The bar is quick-xml, roxmltree, xee and the libxml2 bindings |
| D14 | 2026-09 | Pretty-printing is opt-in |
| D15 | 2026-09 | `xpath_one::<f64>` treats NaN as a failure |
| D16 | 2026-12-05 | `doc/` becomes `docs/` in every member in one release |
| D17 | 2026-12-05 | Pre-built binaries for oxml-cli, then oxml-lsp and oxml-mcp, on Linux (gnu and musl), macOS and Windows |
| D18 | 2026-12-05 | A Homebrew tap and npm for oxml-wasm first, deb and rpm after; each new registry account is the maintainer's |
| D19 | 2026-12-05 | Immutable releases, once the workflow drafts, audits and then publishes |
| D20 | 2026-12-05 | Publish ratios against other parsers, never an absolute throughput |
| D21 | 2026-12-05 | `cargo-vet` is approved as a CI tool for oxml-mcp, oxml and xmlschema |
| D22 | 2026-12-05 | The first differentiator is the XPath function registry |
| D23 | 2026-12-02 | markdownlint-cli2 and the latest `ssg` are approved; the Secretive key may sign tags; Scorecard results are published |
| D24 | 2026-12-02 | passmcp gates oxml-mcp's MCP conformance |
| D25 | 2026-12-03 | No personal email: noreply authorship, GitHub private reporting |
| D26 | 2026-12-03 | A Scorecard of 9 or more is out of reach for one maintainer, and that ceiling is accepted |
| D27 | 2026-12-03 | `SCORECARD_TOKEN` is fine-grained, read-only and expires 2027-03-03 |
| D28 | 2026-12-03 | Every `main` requires signed commits and strict checks, with an administrator bypass |
| D29 | 2026-12-05 | The `BranchProtectionID` alerts are dismissed, citing D26 and D28 |
| D31 | 2026-12-09 | The fallible XPath entry points are bounded by default; `EvalContext::unbounded`, `xpath_one_with` and `xpath_all_with` opt out. Settled by releasing 0.0.22 |

## Consequences

- A decision that changes gets a new record that names the one it
  replaces; this table is not edited to match.
- The plan's table says what each decision does to the plan, and links
  here for the decision itself.
- D28 describes the intent. On 2026-12-30 oxml requires one approval,
  oxml-cli, oxml-json and xmlschema require a pull request with none, and
  oxml-lsp, oxml-mcp and oxml-wasm require no pull request; the plan
  tracks the difference.
