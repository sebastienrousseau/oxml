<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<!--
Implementation plan for the oxml family, on ~/Code/IMPLEMENTATION-PLAN-TEMPLATE.md.
The template's rules (labels, scoring, dates, IDs) apply; they are not repeated
here. Check with the standards repository's scripts/check_plan.py. The claude.ai
page in the View field renders this file.
-->

# oxml - Plan

**The denial-of-service holes are closed and the parser is twice as fast; correct entity markup, a stable error model and installable programs stand between oxml and 10.**

This plan covers the whole oxml family. It re-checks plan version 6 (2026-12-09) against `main` at `8bb6e2a` on 2026-12-30, after the family's 0.0.22 release, and against the unmerged `feat/v0.0.23` branches. The engineering average is 6.8, up from 5.4, because the two critical findings and their class are fixed and released and the fast path is merged. The gap to 10 is mostly work on the parser's core (P1.1, P1.2), proof of XPath correctness (P2.2) and distribution (P1.21, P1.23).

| Field | Value |
| --- | --- |
| Status | Draft |
| As of | 2026-12-30 |
| Baseline | `sebastienrousseau/oxml` at `8bb6e2a`, release 0.0.22 |
| Family | oxml (lead), oxml-cli, oxml-json, oxml-lsp, oxml-mcp, oxml-wasm, oxmllib.github.io, xmlschema |
| Owner | Sebastien Rousseau |
| Next review | 2027-01-29 |
| Plan version | 7 (history in section 14) |
| View | <https://claude.ai/artifact/L52qsxSRpgJjSHykbCRhmY> |

**Key Figures:**

| Figure | Value | Source |
| --- | --- | --- |
| Engineering average | 6.8 / 10 | up from 5.4; section 5, scored 2026-12-30 |
| Repository average | 6.6 / 10 | up from 6.1; section 5, scored 2026-12-30 |
| Parse speed against roxmltree | 0.96x | up from 0.42x; `docs/BENCHMARKS.md`, x86_64, 2026-12-10; ships in 0.0.23 |
| W3C XML conformance | 100% | of the 2,557 decided tests; `docs/CONFORMANCE.md`, checked in CI |
| Downloads, oxml | 22,356 | all time, 20,651 of them in the last 90 days; crates.io API, 2026-12-30 |

**Engineering Scorecard:**

| Category | Score | Gap to 10 |
| --- | --- | --- |
| Architecture and Features | 6 | 4 |
| Performance and Resources | 6 | 4 |
| Security and Supply Chain | 8 | 2 |
| Verification and Reliability | 8 | 2 |
| Product, DX and Observability | 6 | 4 |
| **Average** | **6.8** | |

Scored by Claude on 2026-12-30 from the evidence below, for what `main` holds (was 6, 4, 4, 7, 6 on 2026-12-08); not re-scored by the maintainer.

## 1. Status

### Status on 2026-12-30

Every member is released at 0.0.22, every `main` is green, and no alert or issue is open. 0.0.23 is prepared on `feat/v0.0.23` in all eight members and is not merged: it carries the fast path (P1.4), the move to `docs/`, and the checks and packaging that L3 of the portfolio standard asks for. The portfolio audit puts each of the eight at L3 on its branch. The most urgent item is outside the family: three of the maintainer's own crates still resolve an affected oxml (P0.17).

| Measure | Value | How It Was Measured |
| --- | --- | --- |
| Release | 0.0.22 on all 8: oxml 2026-12-09 12:52 UTC, satellites by 15:41 UTC, the site 2026-12-11 | `gh release view --json tagName,publishedAt`, 2026-12-30 |
| Default branch CI | No failed run among the last 12 on any member | `gh run list --branch main --limit 12`, 2026-12-30 |
| Open alerts | 0 Dependabot, 0 code scanning, 0 secret scanning on all 8 | `gh api .../alerts?state=open`, 2026-12-30 |
| Open issues and PRs | 0 issues; 15 Dependabot PRs, all folded into `feat/v0.0.23` | `gh issue list`, `gh pr list`, 2026-12-30 |
| OpenSSF Scorecard | oxml 8.7; oxml-cli and xmlschema 8.4; oxml-json, oxml-lsp, oxml-mcp and oxml-wasm 8.3; the site has none | api.securityscorecards.dev, runs of 2026-12-28 and 29 |
| Advisories | GHSA-ccjf-58vf-f66c and GHSA-jxm2-mmgm-ggm5 published, no CVE ID on either; rustsec/advisory-db#3732 merged 2026-12-11, #3737 open | GitHub API, 2026-12-30 |
| Coverage | At least 95% of lines and 80% of branches in each crate | the floors the `Coverage` jobs enforce |
| Complexity backlog | oxml 18 functions, xmlschema 40, five others 5 in all | `complexity-baseline.tsv`, 2026-12-30 |

| Item | State | Evidence | What Is Left |
| --- | --- | --- | --- |
| P0.1 to P0.5 Security hardening | Done | released in 0.0.21 and 0.0.22 | Nothing |
| P0.6 Disclosure, then proofs | Partial | #3732 merged; 9 Kani harnesses weekly (#123) | CVE IDs, #3737, `parser.rs` depth checks |
| P0.7 Registry token | Partial | the secret is gone from every repository | The owner revokes the token |
| P0.17 Dependents on affected versions | Open | crates.io reverse dependencies | ssg, staticdatagen, wiserone |
| P1.4 Scalar fast path | Done | merged as `457b74f` (#124) | Release; an aarch64 figure |
| P1.5 Site on Workers | Done | the apex answers from the Worker | Nothing |
| P1.11, P1.14, P1.18, P1.20, P1.21, P1.23, P1.33 L3 | Partial | `feat/v0.0.23` in all eight members | Merge, first CI run |
| P1.2 Error model | Next | none yet | The whole item, in 0.0.24 |

**Next:** merge and release 0.0.23 across the family. The error model (P1.2) starts 0.0.24.

### Earlier Status

- 2026-12-10 (after the family's 0.0.22 release): lockstep restored; F77 published as GHSA-jxm2-mmgm-ggm5; rss-gen, metadata-gen and sitemap-gen moved to 0.0.22; the fast path started and the Kani proofs merged.
- 2026-12-09: plan version 6; F74, F75, F77, F78 and F79 fixed for 0.0.22.
- 2026-12-08 (after the 0.0.21 security release): oxml 0.0.21 released with GHSA-ccjf-58vf-f66c (F69, F70, F71, F73, F76); satellites at 0.0.20.
- 2026-12-08 (before it): plan version 5, audit at `923fe01`: 22 new findings, F69 to F90, two of them critical denials of service on default `Limits`.
- 2026-12-05: 0.0.20 released on all 8 members; owner's decisions recorded.
- 2026-12-04: plan version 2 at `550e7c9`, v0.0.19, 6.4 over 15 categories.
- 2026-11-29: plan version 1 at `1f850d9`, v0.0.13, 6.1 over 13 categories; the Security workflow had been red since 2026-11-12 and the family was out of lockstep.
- 2026-10-06: audit at `70de300`, 17 critical or high defects reproduced.
- 2026-10-05: a separate oxmllib.com plan scored the site 6.5 on its own rubric.
- 2026-08-28: suite audit of six repositories; 0.0.7 shipped seven of eight candidates.
- 2026-08-23: all six crates at 0.0.3.

## 2. Decisions

### Open

| ID | Question | Options | Recommendation | Blocks |
| --- | --- | --- | --- | --- |
| D30 | Build C14N? xmloxide and xml-sec ship it, and Peppol, XAdES and ISO 20022 signing need exclusive C14N | A: keep it deferred (D2, D22); B: build C14N 1.0 and exclusive C14N in oxml under D3 | B, after P1.1. D2 (no paid tier) is unaffected | P2.6 |
| D32 | How to prove where dependencies come from? D21 approved `cargo-vet`, exemptions are not allowed, and only the owner can sign an audit | A: import published audit sets and the owner signs the rest, oxml-mcp first; B: an ADR that says the dependency baseline, `cargo deny` and `cargo audit` are enough | A, starting with a count of what the imported sets leave to sign | P1.12 |

### Made

Each decision is recorded in `docs/adr/0012`, unless an earlier record holds it.

| ID | Decision | Date | Effect on the Plan |
| --- | --- | --- | --- |
| D1 | All 8 members share one version and pin siblings at `=N` ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-02 | Every release ships in all 8; xmlschema holds 0.0.23 |
| D2 | No commercial model: no paid tier, no gated feature ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | Section 4; P2.6 waits for a user or D30 |
| D3 | C14N, if built, in oxml; cryptography through `xml-sec` ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | Shapes P2.6 |
| D4 | `oxml-serde` waits until a user asks ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P2.8 Blocked |
| D5 | Keep the site theme; spend the effort on proof pages ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.24 before P2.16 |
| D6 | Site analytics only if cookieless and self-hosted ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | No conversion figure exists |
| D7 | British English ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.18 adds the check |
| D8 | Mutation lives in the core crate ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Shipped |
| D9 | serde support is a separate crate ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Shapes P2.8 |
| D10 | No `ns_map!` macro ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | P2.20 Dropped |
| D11 | `*:local` is a labelled extension ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Shipped |
| D12 | No XSLT and no XPath 3.1 ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-10-06 | Section 9 |
| D13 | The bar is quick-xml, roxmltree, xee and libxml2 bindings ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Section 4 |
| D14 | Pretty-printing is opt-in ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Shipped |
| D15 | `xpath_one::<f64>` treats NaN as a failure ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-09 | Shipped |
| D16 | `doc/` becomes `docs/` in every member in one release ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.18, in 0.0.23 |
| D17 | Pre-built binaries for the three programs ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.21, in 0.0.23 |
| D18 | A Homebrew tap and npm first, deb and rpm after ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.23; the recipes came first, the channels are the owner's |
| D19 | Immutable releases, after a draft and an audit ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.22 |
| D20 | Publish ratios, never an absolute throughput ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.8 Done |
| D21 | `cargo-vet` approved for oxml-mcp, oxml and xmlschema ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | P1.12, waiting on D32 |
| D22 | The XPath function registry is the first differentiator ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | First part of P2.3 |
| D23 | markdownlint-cli2 and the latest `ssg` approved; Scorecard results published ([docs/adr/0009](adr/0009-markdownlint-cli2.md), [docs/adr/0010](adr/0010-publish-scorecard.md)) | 2026-12-02 | P1.15 |
| D24 | passmcp gates oxml-mcp's MCP conformance ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-02 | No item |
| D25 | No personal email; GitHub private reporting ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-03 | Done in 0.0.19 |
| D26 | Scorecard 9 is out of reach for one maintainer ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-03 | Section 5, ceilings |
| D27 | `SCORECARD_TOKEN` is read-only and expires 2027-03-03 ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-03 | Section 8 |
| D28 | Signed commits and strict checks on every `main`, with a bypass ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-03 | P1.15 closes the difference between members |
| D29 | Dismiss the `BranchProtectionID` alerts, citing D26 and D28 ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-05 | 0 open alerts, 2026-12-30 |
| D31 | The fallible XPath entry points are bounded by default ([docs/adr/0012](adr/0012-family-plan-decisions.md)) | 2026-12-09 | P0.4 Done; settled by releasing 0.0.22 |

## 3. Snapshot

**What it does.** oxml parses XML into a mutable tree or a stream of events, evaluates XPath 1.0 and writes XML back. It never opens a file or a socket, so an external entity cannot be fetched unless the caller supplies its text (ADR 0003). Every expansion is charged to one `Limits` value (ADR 0004, ADR 0005), and the crate forbids `unsafe` (ADR 0002). xmlschema adds XSD validation; the other members carry the same engine to a shell, an editor, a browser and an AI agent.

**Stack.** Rust, minimum version 1.89.0, `no_std` with an allocator. No third-party crate in the default build; `libm`, `tokio` and `tracing` are optional. 21,656 lines in `crates/oxml/src`, 9 fuzz targets, 9 Kani harnesses, 12 ADRs, 34 required checks on `main`.

**Family.** Every member is at 0.0.22.

- oxml-cli: XPath queries, checks, XSD validation and summaries from a shell.
- oxml-json: a small JSON reader and writer the servers share.
- oxml-lsp: diagnostics and symbols in an editor.
- oxml-mcp: five XML tools for an AI agent over the Model Context Protocol.
- oxml-wasm: the engine in a browser or an edge runtime.
- oxmllib.github.io: the manual and playground at oxmllib.com.
- xmlschema: XSD 1.0 validation.

**The plan.** Version 6 (2026-12-09) held 32 P1 items after the security release. Since then the fast path merged, the site moved to Cloudflare Workers, and the L3 work was built on branches. The error model, the input-frame tokeniser and the XPath proof have not started.

### Drift Between the Plan and the Code

| Plan Says | Code or Repository Says | Action |
| --- | --- | --- |
| Version 6: F77 and F78 ship in 0.0.22, site on 0.0.20 | Released 2026-12-09; the site is at 0.0.22 | Resolved |
| rustsec/advisory-db#3732 open | Merged 2026-12-11 | Resolved |
| Branch-Protection is 8 on all 7 crates (P0.16) | 8, 4, 4, 4, 3, 3 and 3 | F99, P1.15 |
| Nobody outside depends on oxml | genet-static-dom 0.3.0 does, on an affected version | F98, P0.17, P2.17 |
| `cargo-semver-checks` stays report-only until 1.0 | An unannounced API break fails CI on `feat/v0.0.23` (ADR 0011) | Ceiling removed from section 5 |
| 0.0.23 carries the error model, 0.0.24 the binaries | 0.0.23 carries the fast path and L3; the error model is 0.0.24 | Release map rewritten |
| ssg's bump is deferred by the owner | Still on `^0.0.13` three weeks after the advisory | F98, P0.17 |

## 4. Commercial Lens

| Pillar | Answer |
| --- | --- |
| What | XML parsing, XPath 1.0 and XSD validation in safe Rust, with no file or socket code in the parser, reachable from a shell, an editor, a browser and an AI agent. There is no paid tier (D2) |
| Why us | The W3C XML and XSD suites gate every pull request, resource budgets are proved for every input, and the maintainer's ISO 20022 work is a natural first consumer |
| Why now | The EU Cyber Resilience Act's reporting duties apply since 2026-09-11 and the whole act from 2027-12-11. Advisories against quick-xml, xmloxide and libxml2 in 2026 were unbounded recursion and quadratic paths, the class oxml has now closed. B2B e-invoicing is mandatory in Belgium since 2026-01-01 and is being phased in across France and Germany through 2027 |
| Why this investment | Adoption and trust, not revenue. Work earns its place by making a claim checkable or by letting someone install the tools without Rust |
| Expected returns | None monetary (D2). The measure is downloads and reverse dependencies outside the maintainer's crates: 0 on 2026-12-04, 1 on 2026-12-30 |

**Not in scope commercially:** telemetry in any member, network fetching in the parser, licence changes, and any feature held back behind a licence.

### The 2027 Horizon

Carried over from 2026-12-08, not re-checked, except where a date says otherwise.

- **Regulation asks for evidence.** The Cyber Resilience Act makes vulnerability handling, an SBOM and a support period buyer requirements. oxml has all three; it lacks one page that shows them (P2.1).
- **Parsers fail by exhaustion.** The 2026 advisories against XML parsers were unbounded recursion and quadratic paths. "Every path bounded by one `Limits`" sets oxml apart only while a check holds it (P2.1).
- **E-invoicing needs signatures.** XSD, exclusive C14N and Schematron on a safe base are what that segment asks for (D30).
- **Components for sandboxed hosts.** WASI 0.3 was ratified on 2026-06-11. A component is cheap once oxml-wasm is stable, and nobody has asked (P2.5).
- **Agents call tools without sessions.** MCP 2026-07-28 allows stateless requests; oxml-mcp is gated against it (D24).

### Competitors

Downloads are all time and last 90 days from the crates.io API. Rows dated 2026-12-30 were measured for this version; the others are carried over from 2026-12-04 and 2026-12-08. Vendor claims are their own.

| Tool | Adoption | Best At | Where oxml Stands |
| --- | --- | --- | --- |
| quick-xml 0.43.0 | 686.2M and 242.9M, 2026-12-30 | Fast pull parsing, serde, an event writer | Slower (0.29x for events); adds a tree, XPath, DTD and `no_std` |
| roxmltree 0.21.3 | 150.8M and 71.4M, 2026-12-30 | A fast read-only tree | About level on building a tree (0.96x, x86_64); adds mutation, streaming, XPath and XSD |
| xmloxide 0.6.0 | 110,623 and 45,851, 2026-12-30 | A libxml2 replacement: DTD validation, RelaxNG, Schematron, C14N, HTML5, a C API | Fewer features, no C14N (D30); adds `forbid(unsafe_code)`, `no_std` and MCP |
| simdxml 0.2.1 | 16,444 and 10,532, 2026-12-30 | A structural index; claims 1.1x to 4.0x quick-xml | Slower; adds safety, limits and completeness |
| xml-rs 1.0.0 | 177.6M, 2026-12-04 | A long-lived pull parser | Adds a tree, XPath, `no_std` and limits |
| libxml 0.3.28 | 3.0M, 2026-12-04 | All of libxml2 through C bindings | No C and no `unsafe`; no XSLT |
| sxd-xpath 0.4.2 | 2.8M, 2026-12-04 | XPath 1.0 over sxd-document | A maintained tree with limits; a candidate oracle for P2.2 |
| xot 0.31.2 and xee-xpath 0.1.5 | 354,058 and 189,787, 2026-12-04 | A mutable tree and XPath 3.1 | XPath 1.0 only (D12); adds DTD, `no_std` and XSD |
| xml-sec 0.7.0 | small, 2026-12-08 | C14N, XML-DSig and XML-Enc in Rust | A partner for P2.6 (D3), not a rival |
| libxml2 2.15.4 | not on crates.io, 2026-12-08 | Everything, in C | Memory safety by construction |

**Table stakes oxml lacks:**

- entity text that holds markup becoming elements (P1.1);
- stable error codes (P1.2);
- pre-built binaries and packages (P1.21, P1.23);
- C14N, for signed documents (D30).

**Advantages oxml can own:**

- a published, checked table that ties every expanding path to a limit and to what proves it (P2.1);
- one engine and one version across a library, a CLI, an editor, a browser and an agent;
- conformance figures that CI recomputes.

### Research Baseline

Citations were checked on 2026-12-08.

| Work | Idea | Use in oxml | Mark |
| --- | --- | --- | --- |
| Li and Rigger, ICSE 2024, <https://doi.org/10.1145/3597503.3639208> | Find XPath bugs by comparing processors on generated queries | P2.2 | Kept |
| Gottlob, Koch and Pichler, ACM TODS 2005, <https://doi.org/10.1145/1071610.1071614> | Evaluate XPath in polynomial time | P1.3 | Kept |
| Späth et al., USENIX WOOT 2016 | A catalogue of attacks on XML parsers | Done in P0.5 | Kept |
| Godefroid, Kiezun and Levin, PLDI 2008, <https://doi.org/10.1145/1375581.1375607>; NAUTILUS, NDSS 2019, <https://doi.org/10.14722/ndss.2019.23412> | Fuzz from a grammar | Done in P0.5 | Kept |
| Langdale and Lemire, VLDB J. 2019, <https://doi.org/10.1007/s00778-019-00578-5>; Cameron et al., Euro-Par 2011, <https://doi.org/10.1007/978-3-642-23397-5_2> | Scan many bytes at once | Done in P1.4, with ordinary integers | Kept |
| Keiser and Lemire, SPE 2021, <https://doi.org/10.1002/spe.2920> | Validate UTF-8 quickly | Done in P1.4, the ASCII path only | Kept |
| Diao et al., ACM TODS 2003, <https://doi.org/10.1145/958942.958947> | One automaton for many streaming paths | P2.3 | Kept |
| VanHattum et al., ICSE-SEIP 2022, <https://doi.org/10.1145/3510457.3513031> | Prove Rust code with Kani | P0.6 | Kept |
| Navarro and Sadakane, TALG 2014 | Succinct tree indexes | P2.19 | Cut |

## 5. Scored Audit

### Engineering Scorecard

| Category | Score | Primary Bottleneck | Key Unlock to 10 |
| --- | --- | --- | --- |
| Architecture and Features | 6/10 | Entity text is inserted as characters, not markup, and three grammars must agree | One input-frame tokeniser, P1.1 |
| Performance and Resources | 6/10 | Measured on one x86_64 machine; events still a third of quick-xml's speed | Ratios on CI hosts and P1.6, P1.7 |
| Security and Supply Chain | 8/10 | Dependents on affected versions, no provenance policy, uneven branch rules | P0.17, P1.12, P1.15 |
| Verification and Reliability | 8/10 | XPath correctness has no independent check | Differential harness, P2.2 |
| Product, DX and Observability | 6/10 | No stable error codes, and no released binary or package | P1.2, P1.21, P1.23 |

#### Architecture and Features: 6 to 10

**Strong.** An arena with generational slots makes mutation safe (ADR 0001, ADR 0008). One state machine serves the blocking and the async reader (`stream/machine.rs`). 100% of the 2,557 decided W3C XML tests pass, and 96.1% of the decided XSD tests.

**Blockers.**

- An entity whose text holds markup yields characters, not elements (F72).
- Three grammars have to agree: the tokeniser, `scan.rs` and `probe.rs` (F87).
- Document order changes after a mutation (F84), and declared attribute defaults are dropped (F28).
- `ExternalSource` cannot report an error or a base address (F83).

**Plan blind spots.** Version 6 put the error model and the tokeniser in consecutive releases with no slack; the L3 work took the first of them.

**The 10/10 bar.**

1. Entity markup parses as markup, and ATTLIST defaults apply.
2. One event driver feeds the tree and the stream; no source file exceeds 500 lines.
3. 100% of decided W3C XML and XSD tests, with each undecided group supported or recorded in an ADR.
4. Document order is the specification's before and after mutation.
5. Extension functions, and C14N if D30 says so.

**Gate:** `W3C conformance`, `W3C XSD conformance`, `Fuzz (stream_chunked)`.

#### Performance and Resources: 6 to 10

**Strong.** The tree builds at 0.96x roxmltree and events run at 0.29x quick-xml, from 0.42x and 0.12x. `tests/allocations.rs` holds 0.05 allocations per node and 2.2 per event. The quadratic paths of F71, F76 and F77 are gone and tested.

**Blockers.**

- The ratios come from one x86_64 machine; aarch64 is unmeasured.
- An external entity is fetched again for each reference (F29).
- A changed document is walked again for every evaluation (F85), and `xpath_one` compiles on every call (F31).
- The cost of `tracing` is unknown (F26).

**Plan blind spots.** No item measured aarch64, where many of the family's users run.

**The 10/10 bar.**

1. Ratios for x86_64 and aarch64, recorded with their conditions.
2. Allocation ceilings held by a test.
3. A ratio that falls past its threshold fails CI.
4. Tracing overhead measured with no subscriber.
5. No quadratic path on any audited shape, each held by a test.

**Gate:** `Benchmarks compile and run`, `tests/allocations.rs`.

#### Security and Supply Chain: 8 to 10

**Strong.** Both advisories are fixed and published. Every fallible XPath entry point is bounded by default. Nine Kani harnesses prove the budget arithmetic weekly, and `forbid(unsafe_code)` is checked in CI. Releases carry an SBOM, a signature and provenance, and no registry token is stored.

**Blockers.**

- Published crates still resolve affected versions (F98).
- No CVE ID on either advisory, and one RUSTSEC entry is unmerged (P0.6).
- Branch rules differ between members (F99); dependency provenance has no policy (F57, F97).
- `parser.rs` checks entity depth outside the proved counter (P0.6).

**Plan blind spots.** Version 6 recorded ssg's update as deferred and gave it no item.

**The 10/10 bar.**

1. No maintained crate resolves an affected version.
2. A generated table names each expanding path, its limit and its proof.
3. The same rules on every `main`, with every job required.
4. A provenance policy, enforced.
5. Scorecard 9 or more; not reachable with one maintainer (D26).

**Gate:** `cargo audit`, `cargo deny`, `Forbid unsafe`, the weekly Kani job. The score stays at 8 while the bar's gates are not all required.

#### Verification and Reliability: 8 to 10

**Strong.** Nine fuzz targets run on every pull request, one of them from a DTD grammar. Parse, write, parse is asserted to be stable. Line coverage has a floor of 95% and branch coverage 80%. Miri, three operating systems, three bare-metal targets and the feature powerset are required.

**Blockers.**

- No independent check of XPath results (F23), and fuzzed expressions come from a fixed list (F24).
- No mutation testing and no `wasm32` build of the core (F89).
- 63 functions over a complexity ceiling in the family (F39), and eleven files over 500 lines in oxml (F88).

**Plan blind spots.** Checks were added faster than they were made required (F59).

**The 10/10 bar.**

1. No unexplained difference from libxml2 over 20,000 generated expressions.
2. Weekly mutation testing with a baseline that only shrinks.
3. Empty complexity baselines.
4. Every job in `ci.yml` required.

**Gate:** the required checks on `main`; `Complexity ratchet`.

#### Product, DX and Observability: 6 to 10

**Strong.** A README on the portfolio template in every crate, with a demo made from a committed recipe. Five migration guides, a playground, and a manual in English and French. Agent, support and developer files in every crate since 0.0.22.

**Blockers.**

- Callers match on message text, because no error has a code (F25, F82, F83); offsets are wrong on input with carriage returns (F81).
- No released binary, package, manpage or completion (F35, F61, F62). They are built on `feat/v0.0.23`.
- The site states figures by hand (F48), compiles two of its Rust examples (F44) and says "O(1)" without saying of what (F43).

**Plan blind spots.** The READMEs' own commands had never been run; two were wrong (F94).

**The 10/10 bar.**

1. A documented, stable code on every error.
2. Install without Rust on Linux, macOS and Windows, through two package channels.
3. Every command and snippet in a README or on the site runs in CI.
4. Every figure on the site comes from a tagged release.
5. Lighthouse 100 in four categories and no axe violation.

**Gate:** `README snippets`, `Staged install`, the site's `Build and gate`.

### Repository Standard

Scored by Claude on 2026-12-30 for the family on `main`: a category scores what its weakest member earns, because the members ship as one version. Not re-scored by the maintainer. The branches of 0.0.23 are described but not scored.

| # | Category | Score | Evidence | Gate That Holds It |
| --- | --- | --- | --- | --- |
| C1 | Identity and README | 8 | Template order in every crate, demos from a recipe, a minimum-version policy. The check is required nowhere (F59) | `scripts/check-readme.py` |
| C2 | Documentation | 7 | The manual at oxmllib.com, ADRs and a link check in every crate. `doc/`, not `docs/` (F40); no architecture document in oxml-mcp (F60) | `Doc links` |
| C3 | Build and Install UX | 5 | `cargo` and `make` work everywhere. No install target, manpage or completion (F35); 0.0.23 adds all three | none on `main` |
| C4 | Releases and Pre-built Binaries | 7 | Signed tags, an SBOM, checksums and provenance on every release; Signed-Releases 8, from 2. No binary (F61) | `release.yml` preflight |
| C5 | Packaging and Distribution | 3 | crates.io and the MCP registry only (F62); 0.0.23 adds recipes, not channels | none on `main` |
| C6 | Quality Gates in CI | 8 | Three operating systems, coverage floors, fuzzing, Miri, conformance. API breaks only reported on `main`; no differential check (F23) | 18 to 34 required checks |
| C7 | Supply Chain and Security | 8 | Actions pinned by commit, no stored registry token, Scorecard 8.3 to 8.7. F57, F98, F99 | `cargo audit`, `cargo deny`, `Scorecard analysis` |
| C8 | Community and Governance | 7 | Every community file in every crate since 0.0.22; the site lacks them (F95) | `DCO sign-off` |
| | **Average** | **6.6** | | |

### Score History

| Date | Engineering | Repository | Change and Reason |
| --- | --- | --- | --- |
| 2026-12-30 | 6.8 | 6.6 | Performance 4 to 6 (P1.4), Security 4 to 8 (P0.1 to P0.6 released), Verification 7 to 8 (P0.5, Kani). C4 6 to 7 and C7 7 to 8 (Signed-Releases 2 to 8, tokens removed), C8 5 to 7 (P1.14) |
| 2026-12-08 | 5.4 | 6.1 | Audit at `923fe01`: two critical findings in a published release. First score on the five categories |
| 2026-12-04 | n/a | 6.1 | Eight repository categories of plan version 2; its own average, 6.4, covered 15 categories |
| 2026-11-29 | n/a | n/a | Plan version 1 scored 6.1 over 13 categories, a different set |

### Ceilings Code Cannot Lift

| Item | Today | Ceiling Now | What Lifts It |
| --- | --- | --- | --- |
| Scorecard Code-Review and Contributors | 0 and 0 | 0 with one maintainer | A second maintainer, from another organisation |
| Scorecard overall (L3 asks for 9) | 8.3 to 8.7 | below 9 (D26) | The row above |
| Scorecard Branch-Protection | 3 to 8 | 8 with an administrator bypass (D28) | The owner removing the bypass |
| OpenSSF Best Practices Gold | Silver on six crates, Passing on oxml-json | Silver | A second reviewer and an outside security review |
| CVE IDs | none on two advisories | not ours to assign | The CVE numbering authority |
| Speed from SIMD instructions | not used | none under `forbid(unsafe_code)` | A stable, safe SIMD API in `std` |

## 6. Findings

F1 to F91 keep their numbers from versions 1 to 5. A finding that starts "Closed" has no work left on `main`. Line numbers are at `8bb6e2a` for open findings and at the commit named for closed ones.

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed By |
| --- | --- | --- | --- | --- | --- | --- |
| F1, F2, F12, F15 | Critical | Security and Supply Chain | Closed. XPath, entity-cache, stream and DTD bounds | CHANGELOG `[0.0.10]` and `[0.0.11]` Security | Read | P0.11 |
| F3 to F7 | Critical | Architecture and Features | Closed. XPath 1.0 semantics and axis performance | CHANGELOG `[0.0.10]` | Read | P1.25 |
| F8 to F11 | Critical | Architecture and Features | Closed. Mutation memory, double free, document order, validation | CHANGELOG `[0.0.10]`, `[0.0.11]` | Read | P1.26 |
| F13 | High | Security and Supply Chain | Closed. Any `<?xml...` PI was read as the declaration | `tests/parser_hardening.rs:13-23` now tests `<?xml-stylesheet ...?>` | Read (was Inferred in v1) | P0.11 |
| F14, F16 | High | Architecture and Features | Closed. Chunked streaming and `!Send` async reader | `fuzz/fuzz_targets/stream_chunked.rs`; `tests/async_stream.rs` | Read | P1.27 |
| F17 | High | Product, DX and Observability | Closed. Security docs contradicted the code | CHANGELOG `[0.0.10]` "Documentation corrected" | Read | P1.29 |
| F18 | High | Security and Supply Chain | Closed. RUSTSEC-2026-0486 (rustix) in the core | CHANGELOG `[0.0.17]` Security; 0 alerts 2026-12-04 | Verified | P0.8 |
| F19 | High | Security and Supply Chain | Closed. oxml-mcp `rmcp` RUSTSEC-2026-0462 and unmaintained `chrono` | oxml-mcp `Cargo.lock`: `rmcp` 3.12.0, no `chrono`; 0 alerts | Verified | P0.9 |
| F20 | High | Security and Supply Chain | Closed. oxml-mcp CodeQL `rust/unsafe-deserialization` (#20) | no open CodeQL alert in oxml-mcp, 2026-12-04 | Verified | P0.9 |
| F21 | Medium | Security and Supply Chain | Closed. oxml-mcp `cargo deny` could not find its toolchain | oxml-mcp CI and Security green on `main`, 2026-12-04 | Verified | P0.9 |
| F22 | Medium | Product, DX and Observability | Closed. Lockstep broken (0.0.13 to 0.0.16) | all 8 at 0.0.22, 2026-12-30 | Verified | P0.10 |
| F23 | Medium | Architecture and Features | No differential XPath harness against libxml2 or sxd-xpath; the v1 M2 gate was never built | `grep -ri differential` in oxml finds none, 2026-12-04 | Verified | P2.2 |
| F24 | Medium | Architecture and Features | XPath fuzzing draws expressions from a fixed list | `fuzz/fuzz_targets/xpath_eval.rs:28` `const EXPRS` | Read (was Claimed in v1) | P2.2 |
| F25 | Medium | Verification and Reliability | `ErrorKind::Io(String)` drops the source chain; no stable error codes for CLI and LSP | `crates/oxml/src/error.rs:102`; no `fn code(` | Read | P1.2, P1.30 |
| F26 | Medium | Performance and Resources | `tracing` is 8 spans with few fields; no overhead benchmark | `git grep` on `8bb6e2a`: 3 in `xpath/mod.rs`, 2 in `stream/reader.rs`, 1 each in `stream/async_reader.rs`, `serialise.rs` and `parser.rs` | Read (count), Claimed (rest) | P1.7 |
| F27 | Low | Architecture and Features | No `futures-io` adapter for the sans-I/O `Core` | `crates/oxml/Cargo.toml:35-47` features: std, libm, xpath, async, tracing | Read | P1.7 |
| F28 | Medium | Architecture and Features | ATTLIST defaults are parsed and discarded (XML 1.0 section 5.1) | `crates/oxml/src/dtd.rs:192` "used for nothing yet"; `:1093` `let _ = self.parse_default_decl(dtd)?` | Read (was Claimed in v1) | P1.6, P1.1 |
| F29 | Medium | Performance and Resources | `ExternalSource::fetch` is called per reference with no per-parse cache | call sites `parser.rs:928`, `parser.rs:2522`, `dtd.rs:1378`; no cache in `external.rs` | Read (call sites), Inferred (no cache elsewhere) | P1.6 |
| F30 | Medium | Architecture and Features | Error offsets on CRLF and decoded input refer to normalised text | audit `parser.rs:190-203` (2026-10-06); reproduced as F81 (2026-12-08) | Verified (was Claimed) | P1.2 |
| F31 | Low | Performance and Resources | `Document::xpath_one` recompiles on every call; `translate()` is no longer O(len x from) (`BTreeMap`, `xpath/functions.rs:381`) | `xpath/typed.rs:220`, no cache | Read | P1.2, P1.30 |
| F32 | Low | Performance and Resources | Closed. Ratios are measured and no absolute MB/s is recorded. Decided on 2026-12-05 (D20): ratios only | `docs/BENCHMARKS.md` | Read | P1.8 |
| F33 | Low | Product, DX and Observability | `docs/HANDOVER.md` describes the branches of 2026-08-23 | `docs/HANDOVER.md:3` | Read | P1.18 |
| F34 | Low | Verification and Reliability | Two near-duplicate test files, `attribute_normalisation.rs` and `attribute_normalization.rs` | `crates/oxml/tests/` | Verified | P1.18 |
| F35 | Medium | Product, DX and Observability | No program had an install contract, a generated manpage or completions | `GNUmakefile` and `src/command_line.rs` on `feat/v0.0.23` in the three programs | Verified | P1.20 |
| F36 | Medium | Product, DX and Observability | Community and developer files were missing across the family. They shipped in 0.0.22, except xmlschema's `.compliance.yml` and a container CI builds, which are on its `feat/v0.0.23` | `gh api repos/sebastienrousseau/xmlschema/contents/...` answers 404, 2026-12-30 | Verified | P1.14 |
| F37 | Low | Security and Supply Chain | Scorecard License is 9 in five crates and in xmlschema, and 10 in oxml-mcp, whose root `LICENSE` is a full licence text | Scorecard API, 2026-12-28 and 29: "project license file does not contain an FSF or OSI license" | Verified | P1.10 |
| F38 | Medium | Security and Supply Chain | Closed. Scorecard Vulnerabilities alerts in oxml and oxml-mcp | 0 such alerts, 2026-12-04 | Verified | P0.8, P0.9 |
| F39 | Medium | Verification and Reliability | Complexity baselines: xmlschema 40, oxml 18, oxml-json 2, oxml-cli, oxml-lsp and oxml-mcp 1 each, oxml-wasm 0 | `tail -n +2 complexity-baseline.tsv`, counted 2026-12-30 | Verified | P1.9 |
| F40 | Medium | Product, DX and Observability | The documentation root was `doc/`; it is `docs/` in all 8 on `feat/v0.0.23` | `git ls-files doc` finds nothing in any of them | Verified | P1.18 |
| F41 | High | Product, DX and Observability | `std::error.Error` in `content/migrate-lxml.md` | `git grep` finds none on site `feat/v0.0.20` | Verified | P1.16 |
| F42 | Medium | Product, DX and Observability | "Rigorously" and "Rigorous" remain (`content/conformance.md:70`, `content/schema.md:70`); "Battle-tested" is gone | `content/conformance.md:13`, `content/schema.md:13` at `4a80968` | Verified | P1.16 |
| F43 | Medium | Product, DX and Observability | The homepage says "O(1)" without the operation it holds for | `content/index.md:43`, `:63`, `:114` at `4a80968` | Verified | P1.16 |
| F44 | Medium | Product, DX and Observability | Only `examples/hero.rs` and `tree.rs` are compiled, with `cargo check`; 13 Rust blocks in content pages are not | `grep -c` of Rust blocks in `content/*.md`: cookbook 4, migrate-roxmltree 4, migrate-lxml 3, schema 1, xpath 1; `make test-snippets` runs `cargo check` on two examples | Verified | P1.16 |
| F45 | Low | Product, DX and Observability | The language switch links `?lang=en` and `/fr/?lang=fr` | `lang_1_url` and `lang_2_url` in every page's front matter at `4a80968` | Verified | P1.19 |
| F46 | Low | Product, DX and Observability | The homepage `<title>` holds an em dash | live `<title>`, 2026-12-30 | Verified | P1.19 |
| F47 | Medium | Product, DX and Observability | No axe, Pa11y or Lighthouse job runs; `ssg audit` checks accessibility rules on every build | site `.github/workflows/quality-gate.yml` | Verified | P1.19 |
| F48 | Medium | Product, DX and Observability | Benchmarks, conformance and security pages are hand-written, not generated from CI artefacts | `content/benchmarks.md`, `content/conformance.md`; only `scripts/generate_llms.py` exists | Inferred | P1.24 |
| F49 | Low | Product, DX and Observability | `/llms.txt` and `/llms-full.txt` exist, per-page Markdown (`/index.md`) returns 404 | `curl https://oxmllib.com/index.md`: 404, 2026-12-30 | Verified | P1.24 |
| F50 | Low | Product, DX and Observability | The site had no `SECURITY.md` and publishes no Scorecard; the file, the workflow, `KEYS.asc` and deploy provenance are on its `feat/v0.0.23` | Scorecard API answers no result, 2026-12-30 | Verified | P1.17, P1.19 |
| F51 | Medium | Architecture and Features | No `graft`: a subtree cannot move between documents with namespace re-prefixing | no `fn graft` in `crates/oxml/src` | Verified | P2.7 |
| F52 | Low | Product, DX and Observability | Closed. Premise errors in the ergonomics draft (axes, functions, entity protection existed) | plan v1 M7 table | Read | None: wrong premise |
| F53 | Medium | Security and Supply Chain | A long-lived `CARGO_REGISTRY_TOKEN` was stored in all 7 crate repositories. The secret is gone; the token itself is not known to be revoked | `gh secret list`, 2026-12-30: only `SCORECARD_TOKEN`, plus oxml's two Cloudflare secrets | Verified | P0.7 |
| F54 | Medium | Product, DX and Observability | Closed. Six satellites kept their own `docs/ROADMAP.md`, a second plan for the same family (AGENTS.md 13.1), with no superseded banner | `find -iname '*roadmap*'` in each member | Verified | P0.15 |
| F55 | Low | Security and Supply Chain | Closed. Scorecard Branch-Protection ended in an error on five crates | every crate scored on 2026-12-28 and 29 | Verified (score), Inferred (cause) | P0.16 |
| F56 | Medium | Product, DX and Observability | Scorecard Signed-Releases is 8, up from 2: four of the last five releases carry provenance; no release is immutable | Scorecard API, 2026-12-28; `immutable-releases` `false` on all 8, 2026-12-30 | Verified | P1.22 |
| F57 | Low | Security and Supply Chain | No dependency provenance policy (`cargo-vet`, `supply-chain/`) in any member | no `supply-chain/` directory in any member, 2026-12-30 | Verified | P1.12 |
| F58 | Medium | Security and Supply Chain | No member kept a dependency baseline. All 7 crates do on `feat/v0.0.23`: oxml 100 packages, oxml-mcp 109, xmlschema 52, oxml-wasm 45, oxml-cli 2, oxml-lsp 2, oxml-json 0 | `scripts/dependency-baseline.json` | Verified | P1.11 |
| F59 | Low | Product, DX and Observability | The README and Markdown checks run and are required on no `main` | `gh api .../branches/main/protection`: 34, 18, 18, 19, 18, 19 and 20 required checks, none of them these | Verified (lint), Read (README) | P1.15 |
| F60 | Low | Product, DX and Observability | oxml-mcp had no `ARCHITECTURE.md`; it is on `feat/v0.0.23` | oxml-mcp `docs/ARCHITECTURE.md` | Verified | P1.18 |
| F61 | Medium | Product, DX and Observability | No release carries a pre-built binary, and `release.yml` has no dry run. The build is on `feat/v0.0.23` and has never run | `gh release view v0.0.22 -R sebastienrousseau/oxml-cli --json assets` | Verified | P1.21 |
| F62 | Medium | Product, DX and Observability | No packaging beyond crates.io. Recipes for five formats are on `feat/v0.0.23`; no channel is open | `pkg/generate.py`; `https://registry.npmjs.org/oxml-wasm` had no package on 2026-12-04 | Verified | P1.23 |
| F63 | Medium | Architecture and Features | xmlschema passes 96.1% of decided XSD tests; `xs:redefine` and substitution groups are not enforced | xmlschema `README.md:165`, `docs/ROADMAP.md`, `src/support.rs:197` | Read | P2.9 |
| F64 | Low | Architecture and Features | 28 W3C XML tests reach no decision: 14 need namespace processing off, 8 Namespaces 1.1, 6 other encodings | `docs/CONFORMANCE.md:94,203` | Read | P2.10 |
| F65 | Low | Security and Supply Chain | oxml-json's OpenSSF Best Practices badge is Passing (Scorecard 5); the other six crates are Silver (7) | Scorecard API CII-Best-Practices, 2026-12-03 | Verified | P1.13 |
| F66 | Low | Product, DX and Observability | The site had no `CONTRIBUTING.md`; `http://www` now reaches the apex in one hop | `curl -sI http://www.oxmllib.com/x/?q=1`: 301 to `https://oxmllib.com/x/?q=1`, 2026-12-30 | Verified | P1.17 |
| F67 | Medium | Security and Supply Chain | Closed. ClusterFuzzLite ran on no member's `main` | `.clusterfuzzlite/` in all 7 crates since 0.0.20 | Verified | P0.12 |
| F68 | Low | Product, DX and Observability | The 0.0.10 CHANGELOG ("replaces the stored registry token") reads as done while F53 holds | `CHANGELOG.md:383` | Read | P0.7 |
| F69 | Critical | Security and Supply Chain | Closed. Entity references in an ATTLIST default were followed by `check_att_value` with no memo and no budget: a doubling chain cost 4x per two levels (653 bytes at 22 levels took 243 ms; 40 levels would take hours, extrapolated); affected `parse` and the stream, oxml 0.0.4 to 0.0.20 | `dtd.rs:1621-1692`, called at `:1216`; probe at 16, 18, 20, 22 levels: 3, 14, 59, 243 ms (`923fe01`) | Verified | P0.1 |
| F70 | Critical | Security and Supply Chain | Closed. The same recursion had no depth bound: a linear chain of 80,000 entities (2.1 MB, under the 16 MB `max_dtd_bytes` default) aborted the process with a stack overflow; Tokio's 2 MB worker stacks lower the threshold; `visiting.contains` was O(n^2) | `dtd.rs:1686`; `fatal runtime error: stack overflow, aborting` (`923fe01`) | Verified | P0.1 |
| F71 | High | Security and Supply Chain | Closed. `next_reference` ran `find("<![CDATA[")` over the rest of the text for every `&`, so `expand_text` was quadratic: 400 KB took 16.2 s | `parser.rs:594-613`, `:2548`; after the fix, 8 references to a 400 KB entity: 12.9 s before, 43 ms after | Verified | P0.2 |
| F72 | High | Architecture and Features | Entity replacement text is validated as markup, then inserted as characters: `<!ENTITY e "<b>x</b>">` gives a text node, not an element; `docs/CONFORMANCE.md:73` and `docs/ROADMAP.md:69` say it is "included as markup" | `oxml::parse` on `feat/v0.0.23`, 2026-12-30: `to_xml` gives `<r>&lt;b&gt;x&lt;/b&gt;</r>` and `count(//b)` is 0 | Verified | P1.1 |
| F73 | High | Security and Supply Chain | Closed. The serialiser recursed per level and the mutation API has no depth cap: a 200,000-deep tree built with `append_element` overflowed the stack in `to_xml()` | `serialise.rs:265-399`, `tree/mutate.rs:143`; after the fix the same chain serialises in 0.4 s, output byte-for-byte unchanged | Verified | P0.3 |
| F74 | Medium | Security and Supply Chain | Closed. `try_to_xml` returns `Ok` for a tree deeper than `MAX_DEPTH` (256) that cannot be parsed back; the round-trip promise at `serialise.rs:53-56` fails | fixed by `ff44621`, released in 0.0.22 | Verified | P0.3 |
| F75 | High | Security and Supply Chain | Closed. `evaluate`, `xpath_one`, `xpath_all` and `EvalContext::new()` carry no evaluation budget: `count(//a[//a[//a]])` on 400 elements takes 2.49 s; documented as residual risk, but it is the default path | fixed by `51d7401` for the fallible entry points, released in 0.0.22 | Verified | P0.4 |
| F76 | Medium | Security and Supply Chain | Closed. The streaming duplicate-attribute check was O(n^2), the RUSTSEC-2026-0194 shape the tree parser already fixed (4,000 attributes: stream 433 ms, tree 47 ms) | `stream/scan.rs:587-596`; after the fix, 4,000 attributes: 451 ms before, 71 ms after | Verified | P0.2 |
| F77 | Medium | Security and Supply Chain | Closed. The streaming reader's name table and `entity_cache` only grow, so an endless stream of unique names breaks the bounded-memory claim | fixed by `b9c7865`, released in 0.0.22; GHSA-jxm2-mmgm-ggm5; 200,000 unique names: 84 MB before, 1.1 MB after | Verified | P0.2 |
| F78 | Medium | Architecture and Features | Closed. The expansion budget is charged once per nesting level plus the validation sub-parse, so correct documents fail early; limit errors inside PE-built declarations are swallowed | fixed by `4c3788b`, released in 0.0.22 | Verified | P0.2 |
| F79 | Medium | Verification and Reliability | Closed. No fuzz target or property asserts that parse, then `to_xml`, then parse is a fixed point for accepted input; no fuzz target aims at DTD-heavy input or checks time per byte | fixed by `1025819`, released in 0.0.22 | Read | P0.5 |
| F80 | Medium | Performance and Resources | Closed. The tree parser made 4 to 5 full passes and always copied its input | one pass since `457b74f`; tree 0.32x to 0.96x roxmltree, events 0.09x to 0.29x quick-xml | Read | P1.4 |
| F81 | Medium | Architecture and Features | Error offsets refer to the line-ending-normalised (and decoded) text: `<r>\r\n\r\n\r\n<a></b></r>` reports 9 where the input byte is 12; confirms F30 | same run: `MismatchedEndTag` at offset 9 | Verified | P1.2 |
| F82 | Medium | Verification and Reliability | `Error` has public fields and is not `#[non_exhaustive]`; neither are `Encoding`, `EvalError`, `NodeError`, `NodeKind`, `QueryError`, `Value` or the public XPath AST; `XPathError` is an offset plus free text | `error.rs:17`, `encoding.rs:32`; `git grep non_exhaustive` finds `ErrorKind`, `Limits`, `QueryError` and the stream events only | Read | P1.2 |
| F83 | Medium | Verification and Reliability | `Unterminated(&'static str)` and `MalformedDtd(&'static str)` are free text, and `error_kind` classifies limit hits by comparing strings; `ExternalSource::fetch` returns `Option<&str>`: no error, no owned or lazy content, no base URI, and no `Sync` bound where the readers require one | `error.rs:63`, `:108`, `dtd.rs:257-267`, `external.rs` | Read | P1.2 |
| F84 | Medium | Architecture and Features | Document order differs before and after mutation: the first node of the union of `/r/@a` and `/r/namespace::p` is the attribute on a fresh parse and the namespace node after any `set_attribute`. XPath 1.0 section 5 puts namespace nodes first | same run: `name()` of the first node is `a` before and `p` after | Verified | P1.3 |
| F85 | Low | Performance and Resources | On a dirty document every evaluation re-walks the whole tree; `Seen` allocates an arena-sized `Vec<bool>` per step | `xpath/eval.rs:469` `slots: Vec<bool>` | Read | P1.3 |
| F86 | Low | Architecture and Features | Slot generations wrap at `u32` (stale `NodeId` aliasing after 2^31 reuses of one slot, not reproduced); `compact()` never shrinks `nodes` or `spans`; `element_by_id` can return a dead id | `tree.rs:63`, `:843-845`; `tree/compact.rs` | Read | P1.3 |
| F87 | Medium | Architecture and Features | Three grammars must agree: the tokeniser, `scan.rs` (mirrors the tree driver "arm for arm", with `collapse`, end tags and the Char check copied) and `probe.rs`; only `stream_chunked` fuzzing guards the agreement | `scan.rs:465-499,618-631`, `probe.rs` | Read | P1.1 |
| F88 | Low | Verification and Reliability | Eleven files over 500 lines: `parser.rs` 3,159, `dtd.rs` 2,072, `tree.rs` 1,219, `stream/scan.rs` 715, `stream/machine.rs` 691, `xpath/eval.rs` 655, `encoding.rs` 602 and four more; no per-file ceiling in `check-complexity.py` | `wc -l` on `8bb6e2a` | Verified | P1.9 |
| F89 | Low | Verification and Reliability | No mutation testing and no `wasm32` build in the core's CI. Kani runs weekly since #123 | `git grep` of `.github/workflows/`, 2026-12-30 | Read | P2.4 |
| F90 | Medium | Product, DX and Observability | Closed. oxmllib.com was served by GitHub Pages | served by the Worker; the Pages API answers 404, 2026-12-30 | Read | P1.5 |
| F91 | Low | Product, DX and Observability | Closed. The issue chooser linked Discussions, which are off; it links `SUPPORT.md` since 0.0.22 | `.github/ISSUE_TEMPLATE/config.yml` | Verified | P1.14 |
| F92 | Medium | Product, DX and Observability | The satellites declared no tier and lacked an install contract, a reproducible-build check, an API check, a README snippet run and a container built in CI. All are done on `feat/v0.0.23` | `audit_compliance.py` on each `main`, 2026-12-30 | Verified | P1.33 |
| F93 | Low | Product, DX and Observability | oxml-mcp's `BENCHMARKS.md` gave figures for functions its benchmark no longer measures | `benches/protocol.rs` against `doc/BENCHMARKS.md` at `9ede3c5` | Verified | P1.33 |
| F94 | Low | Product, DX and Observability | Two READMEs were wrong: oxml-cli showed 21 nodes where the program prints 23, and oxml-lsp's Quick Start used a file that does not exist. The new snippet check found both | `scripts/test-readme-snippets.py`, 2026-12-30 | Verified | P1.33 |
| F95 | Medium | Product, DX and Observability | The site had no `AGENTS.md`, architecture document or tier, and its README did not follow the template | file listing at `4a80968` | Verified | P1.17 |
| F96 | Low | Product, DX and Observability | Every page on the site holds an em dash, against the portfolio's writing rule | count of U+2014 in `content/` at `4a80968`: every one of 38 files | Verified | P1.16 |
| F97 | Low | Security and Supply Chain | `cargo-vet` is approved (D21) and set up nowhere. Clearing it without exemptions needs audits only the owner can sign | 109 packages in oxml-mcp's lockfile | Verified | P1.12 |
| F98 | High | Security and Supply Chain | Three of the maintainer's published crates still resolve an affected oxml: ssg 0.0.77 (`^0.0.13`), staticdatagen 0.0.36 and wiserone 0.0.25 (`^0.0.20`). So does genet-static-dom 0.3.0 (`^0.0.13`), an outside crate | crates.io reverse dependencies, 2026-12-30 | Verified | P0.17 |
| F99 | Medium | Security and Supply Chain | Branch protection differs from D28: oxml requires one approval, oxml-cli, oxml-json and xmlschema none, and oxml-lsp, oxml-mcp and oxml-wasm no pull request at all. Scorecard Branch-Protection is 8, 4, 4, 4, 3, 3 and 3 | `gh api .../branches/main/protection`, Scorecard API, 2026-12-30 | Verified | P1.15 |
| F100 | Low | Verification and Reliability | CI pins passmcp 0.0.10. Version 0.0.11 warns that oxml-mcp's five read-only tools answer without credentials over HTTP, and the policy allows no warning, so moving the pin fails the gate until the owner accepts that behaviour in `.passmcp/policy.json` or the server gains a token | both versions run against the 0.0.23 branch, 2026-12-30: 0.0.10 scores 100 with no warning, 0.0.11 scores 99 with `auth.unauthenticated_tools` | Verified | P1.15 |
| F101 | Low | Security and Supply Chain | `https://oxmllib.com/.well-known/security.txt` is Cloudflare's managed file, with a mail contact, against D25; the site builds one that names GitHub private reporting | `curl -s` of the live address, 2026-12-30 | Verified | P1.17 |

## 7. The Plan

Every item is marked Kept, Modified, Added or Cut against plan version 6. Each phase can ship on its own.

### P0: Critical Fixes and Live Obligations (0.0.20 to 0.0.23)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P0.1 Bound DTD entity validation (WP-SEC1) | Kept | Done | Each entity checked once per default, iteratively, charged to `Limits` | Released in 0.0.21 (`9371835`) and 0.0.22 (`864c4d0`); `tests/security_budgets.rs` |
| P0.2 Remove the quadratic and unbounded paths (WP-SEC2) | Kept | Done | CDATA search, stream duplicate check, name table and entity budget made linear and bounded | Released in 0.0.21 (`4316073`, `1059c92`) and 0.0.22 (`4c3788b`, `b9c7865`; GHSA-jxm2-mmgm-ggm5) |
| P0.3 Iterative serialiser and an honest round trip (WP-SEC3) | Kept | Done | One loop over an explicit stack; `try_to_xml` refuses what cannot be parsed back | Released in 0.0.21 (`9ebbb8a`) and 0.0.22 (`ff44621`) |
| P0.4 Bounded XPath by default (WP-SEC4) | Kept | Done | Fallible entry points bounded by default, with explicit opt-outs (D31) | Released in 0.0.22 (`51d7401`); `tests/xpath_limits.rs` |
| P0.5 Fuzzing that finds this class (WP-SEC5) | Kept | Done | `dtd_grammar` target and the round trip asserted in `parse` | Released in 0.0.22 (`1025819`); `Fuzz (dtd_grammar)` |
| P0.6 Disclosure, then proofs (WP-SEC6) | Modified | Partial | Advisories, RUSTSEC entries, Kani proofs of the budget arithmetic | CVE IDs assigned, rustsec/advisory-db#3737 merged, `parser.rs` depth checks under the proved counter. So far: both advisories published, #3732 merged 2026-12-11, 9 harnesses weekly (#123) |
| P0.7 Remove the unused registry token (WP-SC1) | Kept | Partial | Delete the stored crates.io token and revoke it | The owner revokes it on crates.io. The secret is gone from all 7 crates (`gh secret list`, 2026-12-30) |
| P0.8 Clear RUSTSEC-2026-0486 in the core (WP-H1) | Kept | Done | `rustix` 1.1.6 | CHANGELOG `[0.0.17]`; 0 alerts, 2026-12-30 |
| P0.9 Clear oxml-mcp advisories and the CodeQL error (WP-H2) | Kept | Done | `rmcp` updated, `chrono` removed | 0 open alerts, 2026-12-30 |
| P0.10 Restore lockstep (WP-H3) | Kept | Done | One version for all 8 members | All at 0.0.22, 2026-12-30 |
| P0.11 XPath budget, entity cache, DTD and stream limits (WP-M1) | Kept | Done | Limits on every path the 2026-10-06 audit found | CHANGELOG `[0.0.10]`, `[0.0.11]` |
| P0.12 ClusterFuzzLite and stable seed replay in every crate (WP-F1) | Kept | Done | `.clusterfuzzlite/`, `fuzz.yml`, `make fuzz-replay` | Released in 0.0.20 on all 7 crates |
| P0.13 Release fixes on the 0.0.20 branches (WP-R2) | Kept | Done | Provenance test paths and asset names | Released in 0.0.20 (`b9e5e7e`, oxml-json `30c6bdc`) |
| P0.14 Versioned playground engine URLs (WP-W5) | Kept | Done | The engine URLs carry the family version | Site PR #5, tag `v0.0.20` |
| P0.15 One implementation plan for the family (WP-P2) | Modified | Done | This file; the satellites' `ROADMAP.md` files are superseded, and each satellite's `docs/IMPLEMENTATION-PLAN.md` points here | `check_plan.py` passes on this file, 2026-12-30 |
| P0.16 Confirm Scorecard reads branch protection (WP-SC5) | Kept | Done | The token lets Scorecard read the rules | No member scores -1, 2026-12-28 and 29 runs. The scores themselves are F99, under P1.15 |
| P0.17 Move the remaining dependents off affected versions | Added | Open | ssg, staticdatagen and wiserone require oxml 0.0.22 or later | No published version of the maintainer's crates resolves oxml 0.0.21 or older (crates.io reverse dependencies) |

### P1: Core Architecture and Performance (0.0.20 to 0.0.26)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P1.1 One input-frame tokeniser for tree and stream (WP-A1) | Kept | Open | Entity text becomes an input frame, one event driver feeds both readers, ATTLIST defaults apply | An entity holding markup yields elements; the W3C ratchet holds; no touched file over 500 lines |
| P1.2 Error model before 0.1 (WP-A2) | Kept | Next | Stable codes, typed reasons, source offsets, a fallible `ExternalSource` | The code table is generated and checked; the CRLF probe reports offset 12; oxml-cli and oxml-lsp print codes |
| P1.3 Tree and XPath correctness and hygiene (WP-A3) | Kept | Open | One document order before and after mutation; bitset for `Seen`; slot retirement | The order probe gives the namespace node both times; the nested-predicate probe under 10x a single level |
| P1.4 Single-pass scalar fast path (WP-PERF1) | Modified | Done | One SWAR pre-pass in safe code, reused buffers, a 64-slot name cache | Merged as `457b74f` (#124), ships in 0.0.23: tree 0.96x roxmltree, events 0.29x quick-xml, 0.01 allocations per node, on x86_64. Not measured on aarch64 |
| P1.5 oxmllib.com on Cloudflare Workers (WP-W7) | Modified | Done | Workers static assets with a preview, deployed by CI; GitHub Pages retired | The apex answers from the Worker and the Pages API answers 404, 2026-12-30 |
| P1.6 Parser leftovers from the 2026-10-06 audit (WP-P1) | Kept | Open | One external fetch per system id per parse | The remaining probes pass and the W3C ratchet holds |
| P1.7 `futures-io` adapter and real tracing (WP-S2) | Kept | Open | An adapter over `Core`; spans with fields; an overhead benchmark | The agreement test and the feature powerset pass; the overhead is recorded |
| P1.8 Ratios only, and say so (WP-B1) | Modified | Done | D20 recorded where a reader looks for a figure | `docs/BENCHMARKS.md` states the decision, on `feat/v0.0.23`, not merged |
| P1.9 Shrink the complexity backlog worst-first (WP-Q1) | Kept | Partial | At least the worst function in oxml and xmlschema each release, plus a per-file ceiling | Every baseline is empty. 2026-12-30: xmlschema 40, oxml 18, oxml-json 2, oxml-cli, oxml-lsp and oxml-mcp 1 each, oxml-wasm 0 |
| P1.10 REUSE layout, KEYS.asc and a verification guide (WP-SC2) | Modified | Partial | Licence texts, SPDX checks, keys and `docs/VERIFYING.md` | Scorecard License 10 on all 7 crates. The files shipped in 0.0.22; License is 10 on oxml-mcp and xmlschema scores 9 with the rest |
| P1.11 Committed dependency baseline per lockfile (WP-SC3) | Modified | Partial | `scripts/dependency-gate.py` with a baseline that may only shrink | A required check on all 7 crates. Done for all 7, on `feat/v0.0.23`, not merged |
| P1.12 Dependency provenance policy (WP-SC4) | Modified | Blocked | `cargo vet` for oxml-mcp, oxml and xmlschema (D21) | The job is required with no exemptions. Blocked on D32: the audits need the owner's signature |
| P1.13 Silver badge for oxml-json (WP-SC6) | Kept | Blocked | The Silver criteria on bestpractices.dev | Scorecard reports 7 for CII-Best-Practices (5 on 2026-12-28). The owner fills in the form |
| P1.14 Agent, community and developer files (WP-G2) | Modified | Partial | `AGENTS.md`, `SUPPORT.md`, `DEVELOPMENT.md`, `CITATION.cff` and a development container in every member | The files are in every crate (0.0.22); CI builds the container in all 7, on `feat/v0.0.23`, not merged |
| P1.15 Every gate a required check (WP-G3) | Modified | Partial | The README template and Markdown checks, and every job 0.0.23 adds, required on `main`; the rules D28 describes on every member | `gh api .../branches/main/protection` lists each job on all 7 crates. The jobs exist in all; the settings are the owner's |
| P1.16 Finish the site's credibility fixes (WP-W0) | Kept | Partial | Every Rust block compiled, a word lint, no em dash, every "O(1)" qualified | `make check` runs every snippet and the word lint |
| P1.17 Website standard for oxmllib.com (WP-W6) | Modified | Partial | The runbook, community files and a Scorecard workflow; the zone script | Every check in WEBSITE-STANDARD section 7 passes on the live domain. The files, signing keys and deploy provenance are on `feat/v0.0.23`, not merged; the zone changes are the owner's |
| P1.18 Normalise docs layout and remove drift (WP-D2) | Modified | Partial | `doc/` becomes `docs/` in every member (D16) | `test -d doc` fails in all 8. Done for all 8, on `feat/v0.0.23`, not merged. Left: `docs/HANDOVER.md`, the two attribute-normalisation test files |
| P1.19 Site foundations: clean URLs, titles, CI quality gates (WP-W1) | Kept | Partial | No `?lang=`, no em dash in a title, Lighthouse and axe in CI | Lighthouse 100 in four categories and zero axe violations, required on the site |
| P1.20 Install contract, manpages and completions (WP-I1) | Modified | Partial | `make install` with `PREFIX` and `DESTDIR`; manpage and completions generated from the option table each program parses with | The staged-install check is required. Built for oxml-cli, oxml-lsp and oxml-mcp, on `feat/v0.0.23`, not merged |
| P1.21 Pre-built binaries and a release dry run (WP-I2) | Modified | Partial | Archives per target, static on Linux, in the checksums and provenance | The 0.0.23 release pages list the archives. The `binaries` job is on `feat/v0.0.23`, not merged and has never run; the dry run is not built |
| P1.22 Signed and immutable releases (WP-SC7) | Kept | Partial | Provenance on every release; immutable releases (D19) | Signed-Releases 10 on all 7 crates (8 on 2026-12-28), and immutable releases on (off on all 8) |
| P1.23 Packaging channels (WP-K1) | Modified | Partial | `pkg/` recipes generated from the release build; a Homebrew tap and npm (D18) | Two channels install the binaries in CI. The deb, rpm, Homebrew, Nix and Arch recipes are on `feat/v0.0.23`, not merged; opening a channel is the owner's |
| P1.24 Proof pages generated from CI (WP-W2) | Kept | Open | `proof.json` from core CI feeds the site; `.md` endpoints | Every number on the proof pages comes from a tagged release; `/index.md` answers 200 |
| P1.25 XPath 1.0 semantics (WP-X1) | Kept | Done | The 2026-10-06 semantics findings | CHANGELOG `[0.0.10]` |
| P1.26 Block relocation, kind gates, name validation, document order (WP-T1) | Kept | Done | Mutation made safe (ADR 0008) | CHANGELOG `[0.0.10]` |
| P1.27 Sans-I/O core and chunked agreement (WP-S1) | Kept | Done | One state machine under both readers | `stream/machine.rs`; `Fuzz (stream_chunked)` |
| P1.28 Trusted Publishing, signed tags, SBOM, provenance, locked builds (WP-R0) | Kept | Done | The release pipeline | CHANGELOG `[0.0.10]`, `[0.0.19]` |
| P1.29 Documentation corrected from the code (WP-D1) | Kept | Done | Security documents match the code | CHANGELOG `[0.0.10]` |
| P1.30 Typed errors, error codes and an XPath compile cache (WP-X3) | Cut | Dropped | Merged into P1.2 on 2026-12-08 | One breaking error change, not three |
| P1.31 CLI install UX, binaries and packaging (WP-R1) | Cut | Dropped | Split on 2026-12-04 | Into P1.20, P1.21 and P1.23 |
| P1.32 Governance and supply-chain files (WP-G1) | Cut | Dropped | Split on 2026-12-04 | Into P1.10, P1.12, P1.14 and P1.15 |
| P1.33 L3 checks in every member | Added | Partial | Reproducible build, API breakage, README snippets and a development container checked in CI; migration guides and an architecture document in each crate | `.compliance.yml` says L3 and the portfolio audit agrees for all 7 crates. Done for all 7, on `feat/v0.0.23`, not merged |

### P2: Differentiators Backed by Research (0.0.27 onward)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P2.1 Bounded-by-construction contract | Kept | Open | An ADR and a generated table: each expanding path, its `Limits` field, and what holds it | The table is generated and checked in CI; the CRA page is live before 2027-12-11 |
| P2.2 Differential XPath harness (WP-X2) | Kept | Open | Generated expressions compared with libxml2 (the XPress method) | No unexplained difference over 20,000 cases |
| P2.3 Function registry, streaming XPath subset, event writer, LSP hooks (WP-C2) | Kept | Open | The registry first (D22); each part ships with a consumer | oxml-cli uses `StreamMatcher`; oxml-lsp uses the re-parse hooks |
| P2.4 Weekly cargo-mutants and a `wasm32` check | Kept | Open | Mutation testing on `tree`, `xpath` and `serialise`; a `wasm32-unknown-unknown` check in core CI | Both jobs run and the missed-mutant baseline only shrinks |
| P2.5 WASI 0.3 component, optional | Kept | Blocked | A `wasm32-wasip3` build of oxml-wasm | A host asks for it |
| P2.6 C14N 1.0, 1.1 and Exclusive (WP-C1) | Kept | Blocked | `oxml::c14n`; signatures through `xml-sec` (D3) | Every W3C C14N vector passes. Blocked on D30 |
| P2.7 Graft a subtree from another document (WP-E1) | Kept | Open | `Document::graft` keeps every namespace URI | The re-prefix test passes; the mutate fuzzer grafts between documents |
| P2.8 oxml-serde (WP-E2) | Kept | Blocked | A separate crate (D9) | Published in lockstep. Waits until a user asks (D4) |
| P2.9 xmlschema: redefine and substitution groups (WP-X12) | Kept | Open | Enforce both; ratchet the XSD baseline up | The decided pass rate rises above 96.1% |
| P2.10 The 28 undecided W3C XML tests (WP-X13) | Kept | Open | Support each group or record it as a boundary | Each of the three groups is supported or covered by an ADR |
| P2.11 oxml-mcp: streaming checks and a document handle (WP-X7) | Kept | Open | Stream `xml_check` and `xml_inspect`; an opt-in handle | A document over the memory budget passes `xml_check` |
| P2.12 oxml-cli: streaming check, exit statuses, document namespaces (WP-X8) | Kept | Open | Stream `check`; a status for a broken schema | The new status is tested and in the manpage |
| P2.13 oxml-lsp: incremental sync, schema diagnostics, completion (WP-X9) | Kept | Open | Schema diagnostics through xmlschema | A schema error produces a diagnostic |
| P2.14 oxml-wasm: node handles (WP-X10) | Kept | Open | Opaque handles that later calls accept | `selectFrom` passes under `wasm-pack test --node` |
| P2.15 oxml-json: number fidelity, streaming reader, borrowed parsing (WP-X11) | Kept | Open | Say when a number is not exact | `2^53 + 1` round-trips, or the loss is reported by type |
| P2.16 Site experience: homepage, playground, starter gallery (WP-W3) | Kept | Partial | Homepage order and components on the current theme (D5) | 5 of 5 testers install and query in under 2 minutes |
| P2.17 Site authority and freshness (WP-W4) | Modified | Partial | A libxml2 migration post, listings, a translation check | The translation check is green and three monthly AI-answer entries are logged. A first outside reverse dependency exists (genet-static-dom, 2026-12-30) |
| P2.18 SIMD intrinsics | Cut | Dropped | Needs `unsafe` or nightly Rust | SWAR on `u64` shipped in P1.4 instead |
| P2.19 Succinct tree indexes and raw pre-filters | Cut | Dropped | No benchmark shows the arena is the limit | Section 9 |
| P2.20 `ns_map!` macro (WP-E3) | Cut | Dropped | `compile_with_namespaces` takes a slice | D10 |
| P2.21 Miri kept on the library only | Kept | Done | No wider run under `forbid(unsafe_code)` | `ci.yml`, `cargo miri test --lib` |

### Item Detail

#### P0.6. Disclosure, then proofs

- **Problem:** F69 and F70 were live in a published release. The advisories have no CVE ID yet, and until rustsec/advisory-db#3737 merges `cargo audit` does not flag 0.0.21 for F77. `parser.rs` checks entity depth in place, outside the proved counter.
- **Change:** disclosure through a GitHub security advisory and a RUSTSEC request; the family releases in lockstep; Kani harnesses for `Budget::charge` (no overflow, monotone) and for the entity depth counter, run weekly; `SECURITY.md` states a support period (the latest 0.0.x line).
- **Files:** `SECURITY.md`, Kani harnesses for `limits.rs` and `dtd.rs`, a weekly workflow in `.github/workflows/`. As built: no `Budget` type lives in `limits.rs`; the doctype and parameter-entity budgets of `dtd.rs` charge through `limits::charge` and the `ATTLIST` default walk checks depth through `limits::enter_entity` (`crates/oxml/src/limits/proofs.rs`), and `XPath`'s `Budget::charge` is proved in `crates/oxml/src/xpath/budget/proofs.rs`; `.github/workflows/kani.yml`. `parser.rs` still checks entity depth in place.
- **Interface:** none.

```sh
cargo kani   # weekly; proves Budget::charge cannot overflow or under-charge
```

- **Test first:** `gh api repos/sebastienrousseau/oxml/security-advisories/GHSA-jxm2-mmgm-ggm5 --jq .cve_id` prints nothing today.
- **Done when:** both advisories carry a CVE ID, #3737 is merged, and `parser.rs` charges depth through `limits::enter_entity`.
- **Gate:** a weekly Kani job.
- **Breaking:** none.
- **Rollback:** not applicable to the advisory; remove the job.
- **Effort:** not estimated in plan v5 · **Depends on:** RustSec review; the Kani tool needs approval under AGENTS.md 11 · **Owner:** Sebastien Rousseau

#### P0.7. Remove the unused registry token

- **Problem:** F53, F68.
- **Change:** delete `CARGO_REGISTRY_TOKEN` from the 7 crate repositories and revoke it on crates.io; keep Trusted Publishing as the only path.
- **Files:** none (repository settings).
- **Interface:** none.

```sh
gh secret delete CARGO_REGISTRY_TOKEN -R sebastienrousseau/<repo>
```

- **Test first:** the token still works until the owner revokes it; no check in the repository can see that.
- **Done when:** the token is revoked on crates.io. The secret is already absent in all 7.
- **Gate:** a release-preflight check that fails if the secret exists (proposed).
- **Breaking:** none (no workflow reads it).
- **Rollback:** irreversible for the revoked token; a new token can be issued.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P0.17. Move the remaining dependents off affected versions

- **Problem:** F98. The latest ssg (0.0.77), staticdatagen (0.0.36) and wiserone (0.0.25) require oxml `^0.0.13`, `^0.0.20` and `^0.0.20`. For a 0.0.x crate each of those resolves to that version alone, and all three are affected by both GHSA-ccjf-58vf-f66c and GHSA-jxm2-mmgm-ggm5.
- **Change:** each requires `=0.0.22` or later and is released. genet-static-dom, someone else's crate, requires `^0.0.13`: a note to its author is drafted for the owner to send.
- **Files:** `Cargo.toml` in the three repositories.
- **Interface:** none.

```sh
curl -s https://crates.io/api/v1/crates/oxml/reverse_dependencies
```

- **Test first:** the command lists `^0.0.13` and `^0.0.20` today.
- **Done when:** no crate of the maintainer's lists a requirement below 0.0.22.
- **Gate:** `cargo audit` in each repository, once rustsec/advisory-db#3737 merges.
- **Breaking:** the oxml changes from 0.0.13 to 0.0.22 may need code changes in ssg.
- **Rollback:** none needed.
- **Effort:** S to M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.1. One input-frame tokeniser for tree and stream

- **Problem:** F72, F87, F28.
- **Change:** the tokeniser reads from a stack of input frames, so an entity reference pushes its replacement text as a frame and markup inside it is parsed as markup; entity depth equals the stack height, charged to `Limits`; the tree builder consumes the same event driver as `scan.rs`, which retires the copied `collapse`, end-tag and Char-check code; `probe.rs` stays, held by a property test across chunk sizes on DTD-heavy input; declared ATTLIST defaults are applied on the frames (XML 1.0 section 5.1); `parser.rs` is split under 500 lines per file in the same change.
- **Files:** `crates/oxml/src/{parser,dtd}.rs` (split), `stream/{scan,machine,probe}.rs`, `tree/`.
- **Interface:** internal; trees change for documents whose entities contain markup or whose DTD declares defaults.

```rust,ignore
struct Frames<'a> { stack: Vec<Frame<'a>> }            // bottom = document, above = entity text
struct Frame<'a> { text: Cow<'a, str>, pos: usize, entity: Option<NameId> }
trait Sink { fn event(&mut self, ev: Event<'_>) -> Result<(), Error>; }  // TreeBuilder and stream Core both implement it
```

- **Test first:** `<!ENTITY e "<b>x</b>">` yields an element `b` (fails today); the W3C suite must not lose a test; the stream and tree fuzz agreement continues; the serialise fixed point (P0.5) and characterisation tests land before the refactor.
- **Done when:** those tests pass, the W3C ratchet is unchanged or better, and no source file in `crates/oxml/src` the change touches exceeds 500 lines.
- **Gate:** `W3C conformance`, `Fuzz (stream_chunked)`, `Fuzz (dtd_grammar)`, `Complexity ratchet`.
- **Breaking:** yes: trees for entities with markup, and defaulted attributes (CHANGELOG under Changed).
- **Rollback:** revert the tokeniser change; it is independent of M13's binaries work.
- **Effort:** L, the largest item in the plan · **Depends on:** P0.5 · **Owner:** Sebastien Rousseau

#### P1.2. Error model before 0.1

- **Problem:** F25, F30, F31, F81, F82, F83: `ErrorKind::Io(String)` loses the source; no stable codes, so oxml-cli and oxml-lsp key on message text; offsets refer to normalised text; public enums are not `#[non_exhaustive]`; free-text reasons; `ExternalSource::fetch` has no error type; `xpath_one` recompiles per call.
- **Change:** typed reason enums replace the `&'static str` payloads; a stable `code()` on every error kind, with a generated reference table; `#[non_exhaustive]` on every public enum listed in F82; a `\r` position map translates offsets back to the input; `ExternalSource::fetch` returns a `Result` with owned or borrowed content and takes a base URI; the XPath compile cache lives in a `Query` helper (not in `Document`, to keep it `Sync`).
- **Files:** `crates/oxml/src/{error,external,encoding,parser}.rs`, `xpath/{context,parser,typed}.rs`, `docs/USER-GUIDE.md`.
- **Interface:**

```rust,ignore
#[non_exhaustive] pub struct Error { kind: ErrorKind, offset: usize, source_offset: Option<usize> }
impl Error { pub fn kind(&self) -> &ErrorKind; pub fn code(&self) -> &'static str; pub fn source_offset(&self) -> Option<usize>; }
pub trait ExternalSource: Send + Sync { fn fetch(&self, system_id: &str, base: Option<&str>) -> Result<Option<Cow<'_, str>>, FetchError>; }
```

- **Test first:** a test that every `ErrorKind` has a unique, documented code (fails today: no `code()`); the CRLF probe `<r>\r\n\r\n\r\n<a></b></r>` reports 9 today.
- **Done when:** the code table is generated and checked; the CRLF probe reports offset 12; oxml-cli and oxml-lsp print codes; `cargo-semver-checks` lists exactly the planned breaks.
- **Gate:** `errors.rs` plus the docs drift test; `cargo-semver-checks` report.
- **Breaking:** yes: the error API, `ExternalSource`, and the enums made `#[non_exhaustive]` (CHANGELOG and DEPRECATIONS entries); one breaking error-model change before 0.1, not three.
- **Rollback:** revert before 0.1.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.3. Tree and XPath correctness and hygiene

- **Problem:** F84, F85, F86.
- **Change:** the parser places namespace nodes before attributes, or `order_key` stops using arena order for both; a bitset replaces `Seen`; a slot is retired when its generation would wrap; `element_by_id` checks liveness; document that `compact()` keeps slot vectors; memoise predicate results per context node (Gottlob et al. 2005) for the common `//x[pred]` shapes.
- **Files:** `crates/oxml/src/tree.rs`, `tree/compact.rs`, `parser.rs`, `xpath/eval.rs`.
- **Interface:** none.

```text
(/r/@a | /r/namespace::p)[1]   # the namespace node, before and after set_attribute
```

- **Test first:** the order probe returns different nodes before and after mutation today.
- **Done when:** the order test passes before and after mutation; the n^k probe takes under 10x the single-level time.
- **Gate:** `tree_mutation.rs`, `xpath_conformance.rs`, `Fuzz (mutate)`.
- **Breaking:** none in the API; document order after mutation changes to the specification's (CHANGELOG under Fixed).
- **Rollback:** revert.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.6. Parser leftovers from the 2026-10-06 audit

- **Problem:** external fetch uncached per reference (F29).
- **Change:** re-run the remaining audit probes; for each that reproduces, cache `ExternalSource::fetch` per system id within one parse and charge the budget before normalising.
- **Files:** `crates/oxml/src/{parser,dtd,external}.rs`.
- **Interface:** none beyond P1.2's `ExternalSource`.

```rust,ignore
// one fetch per system id per parse, charged to Limits before normalising
```

- **Test first:** one test per probe; each must fail on today's `main` before its fix, or the finding is closed as wrong premise.
- **Done when:** the probes pass and the W3C ratchet is unchanged or better.
- **Gate:** `W3C conformance`, `external.rs`, `errors.rs`.
- **Breaking:** none (the ATTLIST-defaults break moved to P1.1).
- **Rollback:** revert per fix.
- **Effort:** M · **Depends on:** P2.2, P1.1, P1.2 · **Owner:** Sebastien Rousseau

#### P1.7. `futures-io` adapter and real tracing

- **Problem:** no `futures-io` reader over `Core`; 8 spans with few fields, no overhead benchmark.
- **Change:** a `futures-io` feature with an adapter over `Core`; spans carry `bytes`, `events`, `error`; a criterion bench comparing `tracing` on and off.
- **Files:** `crates/oxml/Cargo.toml`, `stream/` (a new `futures_reader.rs`), `benches/`, `examples/`.
- **Interface:**

```toml
[features]
futures-io = ["dep:futures-io"]
```

- **Test first:** an agreement test between `Reader::new` and the futures adapter, plus `assert_send`; fails today (no adapter).
- **Done when:** the agreement test and the feature powerset pass; the bench records tracing overhead with the subscriber off.
- **Gate:** `Feature powerset`, `async_stream.rs`.
- **Breaking:** none (new optional feature; the optional `futures-io` dependency needs approval under AGENTS.md 11).
- **Rollback:** remove the feature.
- **Effort:** M · **Depends on:** dependency approval · **Owner:** Sebastien Rousseau

#### P1.9. Shrink the complexity backlog worst-first

- **Problem:** F39, led in oxml by `DtdParser::parse_entity_decl` (cyclomatic 28, 116 lines); F88, eleven files over 500 lines and no per-file ceiling in `scripts/check-complexity.py`.
- **Change:** each release brings at least the worst function in oxml and xmlschema under every ceiling, with characterisation tests first, and regenerates the baseline to record the improvement only. Add a 500-line file ceiling with a committed baseline, shrunk worst-first (`parser.rs`, `dtd.rs`).
- **Files:** `complexity-baseline.tsv`, `scripts/check-complexity.py`, the refactored sources.
- **Interface:** none.

```sh
python3 scripts/check-complexity.py
```

- **Test first:** characterisation tests on the function before the refactor.
- **Done when:** every baseline is empty.
- **Gate:** `Complexity ratchet`.
- **Breaking:** none.
- **Rollback:** revert the refactor commit.
- **Effort:** S to M per function · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.10. REUSE layout, KEYS.asc and a verification guide

- **Problem:** F37: Scorecard's License check scores 9 where the root `LICENSE` is a pointer to `LICENSE-APACHE` and `LICENSE-MIT`, and 10 in oxml-mcp, whose `LICENSE` is the Apache text.
- **Change:** the files shipped in 0.0.22. What is left is whether the root `LICENSE` becomes a full licence text in the other six; it is a legal text, so the owner decides.
- **Files:** `LICENSES/`, `KEYS.asc`, `SECURITY.md`, `scripts/gate.sh`, `.github/workflows/ci.yml`.
- **Interface:** none.

```sh
git tag -v v0.0.21 && gh attestation verify oxml-0.0.21.crate --bundle oxml-0.0.21.sigstore.json
```

- **Test first:** Scorecard License is 9 for oxml on 2026-12-29.
- **Done when:** License 10 on all 7 crates and the REUSE step passes.
- **Gate:** `scripts/check-spdx.py` in every gate; `Scorecard analysis`.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.11. Committed dependency baseline per lockfile

- **Problem:** F58.
- **Change:** `scripts/dependency-gate.py` compares crates, actions, container images and CI tools with `scripts/dependency-baseline.json` and fails when one is new; `docs/DEPENDENCIES.md` gives each direct one its reason. All 7 crates have it. Left: merge, and make the check required.
- **Files:** `scripts/dependency-gate.py`, `scripts/dependency-baseline.json`, `docs/DEPENDENCIES.md`, `scripts/gate.sh`, `.github/workflows/ci.yml`.
- **Interface:** none.

```sh
python3 scripts/check-dependencies.py   # fails if Cargo.lock gains a package
```

- **Test first:** add a dev-dependency locally; the check must fail.
- **Done when:** the step is required on all 7 crates.
- **Gate:** `Dependency baseline` job.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.12. Dependency provenance policy

- **Problem:** F57.
- **Change:** `cargo vet` for oxml-mcp (109 packages), oxml and xmlschema, with imported audit sets and the owner's signed audits for the rest, and no exemptions; or an ADR that says why the dependency baseline, `cargo deny` and `cargo audit` are enough.
- **Files:** `supply-chain/`, `ci.yml`, an ADR.
- **Interface:** none.

```sh
cargo vet --locked
```

- **Test first:** a new unaudited crate makes `cargo vet` fail.
- **Done when:** the job is required, or the ADR is merged.
- **Gate:** `cargo vet` job.
- **Breaking:** none.
- **Rollback:** remove the job and directory.
- **Effort:** M · **Depends on:** D21, D32 · **Owner:** Sebastien Rousseau

#### P1.13. Silver badge for oxml-json

- **Problem:** F65.
- **Change:** complete the Silver criteria for oxml-json, matching the other six.
- **Files:** none.
- **Interface:** none.

```text
Scorecard CII-Best-Practices: 5 -> 7
```

- **Test first:** Scorecard reports "badge detected: Passing" today.
- **Done when:** Scorecard reports Silver for oxml-json.
- **Gate:** `Scorecard analysis`.
- **Breaking:** none.
- **Rollback:** none.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.14. Agent, community and developer files

- **Problem:** F36: on `main`, xmlschema has no `.compliance.yml` and no container that CI builds.
- **Change:** the files shipped in every crate with 0.0.22, and 0.0.23 gives all 7 crates one Dockerfile on a pinned image, built in CI. The family layout script the last plan proposed is not needed: the portfolio audit (`audit_compliance.py`) already compares every member with the same list. Left: merge, and the first CI run.
- **Files:** xmlschema `.compliance.yml`, `.devcontainer/Dockerfile`, `.github/workflows/ci.yml`.
- **Interface:** none.

```sh
python3 scripts/check-family-layout.py
```

- **Test first:** the portfolio audit reports xmlschema's `main` below L3 today.
- **Done when:** the audit reports no missing community file in any member.
- **Gate:** the `devcontainer` job in each member.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.15. Every gate a required check

- **Problem:** F59, F99, F100: the README and Markdown checks run in every crate and are required on none; the rules on `main` differ between members.
- **Change:** the owner adds each member's jobs to its required checks after 0.0.23 merges, and sets the pull request rule D28 describes on the members that lack it. The owner also decides how oxml-mcp meets passmcp 0.0.11.
- **Files:** none (branch protection settings).
- **Interface:** none.

```sh
python3 scripts/check-readme-template.py README.md
```

- **Test first:** `gh api repos/sebastienrousseau/oxml/branches/main/protection --jq .required_status_checks.contexts` does not list `Markdown lint` today.
- **Done when:** both are required checks on all 7 crates.
- **Gate:** `Markdown lint`, `README template`.
- **Breaking:** none.
- **Rollback:** remove the checks from protection.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.16. Finish the site's credibility fixes

- **Problem:** "Rigorously" and "Rigorous" (`content/conformance.md:13`, `content/schema.md:13`); "O(1)" without the operation it holds for (`content/index.md:43`, `:63`, `:114`); 13 Rust blocks in five pages that nothing compiles; an em dash in every page, the homepage title included (F42, F43, F44, F96).
- **Change:** move every Rust block into `examples/` and include it at build time; `make test-snippets` runs, not only checks, each; a word lint (banned list plus the em dash) in `make check`; replace "O(1)" with the operation and shape it holds for, or remove it.
- **Files:** `content/*.md`, `content/fr/*.md`, `examples/*.rs`, `examples/Cargo.toml`, `Makefile`, `scripts/lint_words.py`.
- **Interface:** none.

```sh
make check   # builds, runs every snippet, lints words
```

- **Test first:** the word lint and snippet run fail on site `feat/v0.0.20` (F42 to F44).
- **Done when:** a reviewer who knows the Rust XML ecosystem finds no statement on the homepage they can disprove, and `make check` is green.
- **Gate:** Website workflow `make check`.
- **Breaking:** none.
- **Rollback:** revert the content commit.
- **Effort:** S (2 days, v1 estimate) · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.17. Website standard for oxmllib.com

- **Problem:** F50, F66, F95: the site had no `SECURITY.md`, `CONTRIBUTING.md`, `AGENTS.md` or architecture document, and its README did not follow the template. F101: the live `security.txt` is Cloudflare's, not the site's. DNSSEC, the one-hop `www` and the headers rule are in place since the last version; the cache rule, WAF, rate limit and `security.txt` settings are not.
- **Change:** on the site's `feat/v0.0.23`: the files and checks, `KEYS.asc`, SLSA provenance signed on each production deploy, a floor of 47.3% line coverage for the build scripts, `docs/MIGRATION.md` and a `/json/` chapter in both languages. The owner applies what the runbook still lists: the cache rule, WAF, rate limit, bot settings, and Cloudflare's managed `security.txt` off.
- **Files:** site `AGENTS.md`, `SECURITY.md`, `CONTRIBUTING.md`, `KEYS.asc`, `docs/ARCHITECTURE.md`, `docs/MIGRATION.md`, `docs/WEBSITE-RUNBOOK.md`, `content/json.md`, `scripts/coverage_gate.py`, `.github/workflows/`.
- **Interface:** URLs: `http*://www.oxmllib.com/*` to `https://oxmllib.com/${2}` in one hop.

```sh
curl -sI --max-redirs 0 'http://www.oxmllib.com/x/?q=1'   # expect 301 to https://oxmllib.com/x/?q=1
```

- **Test first:** `https://oxmllib.com/.well-known/security.txt` gives a mail contact instead of GitHub private reporting.
- **Done when:** every check in WEBSITE-STANDARD section 7 passes on the live domain and the Scorecard API returns the site.
- **Gate:** `Build and gate`; the runbook's ticks.
- **Breaking:** none.
- **Rollback:** delete the redirect rule.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.18. Normalise docs layout and remove drift

- **Problem:** F33, F34, F40, F60.
- **Change:** `docs/` is now `docs/` in every member, with every link, script and test path moved, and oxml-mcp has an `ARCHITECTURE.md`. Left: remove `docs/HANDOVER.md`; merge the two attribute-normalisation test files; a British-spelling check (D7).
- **Files:** `docs/HANDOVER.md`; `crates/oxml/tests/attribute_normali*.rs`.
- **Interface:** repository paths change from `docs/` to `docs/`.

```text
docs/ROADMAP.md -> docs/ROADMAP.md
```

- **Test first:** `test -d doc` succeeds on each `main` today.
- **Done when:** `test -d doc` fails in all 8, the link check passes, one attribute-normalisation test file remains.
- **Gate:** doc link check, docs-lint.
- **Breaking:** external deep links to `docs/` on GitHub (not the crate API).
- **Rollback:** `git mv docs doc` and revert link changes.
- **Effort:** M · **Depends on:** D16, D7 · **Owner:** Sebastien Rousseau

#### P1.19. Site foundations: clean URLs, titles, CI quality gates

- **Problem:** F45, F46, F47: page front matter still links `?lang=en` and `?lang=fr`, the homepage title holds an em dash, and no Lighthouse or axe job runs.
- **Change:** drop `?lang=` from `_layouts/header.html:37-38`; a homepage title without an em dash, under 60 characters; Lighthouse CI with the P7 budgets and axe on every page as hard failures; restructure docs into tutorials, how-to, reference and explanation; analytics per D6.
- **Files:** `content/*.md` front matter, `ssg.toml`, `.github/workflows/quality-gate.yml`.
- **Interface:** URLs `/` and `/fr/` only; old `?lang=` forms redirect.

```sh
npx --yes @lhci/cli@0.15.1 autorun
```

- **Test first:** Lighthouse and axe jobs run against today's build and report the current failures (tools need approval under AGENTS.md 11).
- **Done when:** Lighthouse 100 in four categories, zero axe violations, the Rich Results test passes, no `?lang=` and no em dash in built titles.
- **Gate:** Lighthouse CI and axe jobs, required on the site repository.
- **Breaking:** old `?lang=` URLs redirect.
- **Rollback:** revert the layout commit.
- **Effort:** M (2 weeks part-time, v1 estimate) · **Depends on:** P1.16, D6 · **Owner:** Sebastien Rousseau

#### P1.20. Install contract, manpages and completions

- **Problem:** F35.
- **Change:** built on `feat/v0.0.23` for the three programs: `GNUmakefile` with `install` and `uninstall`, and `src/command_line.rs`, the one table each program parses with, which prints its own help, `--manpage` and `--completions`. No crate was added. Left: merge, release, and make the check required.
- **Files:** `GNUmakefile`, `src/command_line.rs`, `scripts/test-install.sh`, `.github/workflows/ci.yml` in oxml-cli, oxml-lsp and oxml-mcp.
- **Interface:** installed paths.

```sh
make DESTDIR=/tmp/stage PREFIX=/usr/local install
# /tmp/stage/usr/local/bin/oxml, share/man/man1/oxml.1, completion files
```

- **Test first:** a CI job asserting the staged tree fails today (no GNUmakefile).
- **Done when:** the staged-install job is green and required.
- **Gate:** `Staged install`.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.21. Pre-built binaries and a release dry run

- **Problem:** F61.
- **Change:** `release.yml` in the three programs builds an archive per target with the binary, manpage, completions and licences, adds each to the checksums and provenance, and links the Linux builds statically. It has never run. Left: a `workflow_dispatch` run that does everything except publish.
- **Files:** `.github/workflows/release.yml` and `scripts/package-binary.sh` in oxml-cli, oxml-lsp and oxml-mcp.
- **Interface:** new release assets.

```text
oxml-cli-0.0.24-x86_64-unknown-linux-musl.tar.gz
```

- **Test first:** a dry run asserts the expected asset list and fails today.
- **Done when:** the 0.0.24 release pages list the archives and a musl binary runs in a bare container.
- **Gate:** release dry-run job on the release PR.
- **Breaking:** none.
- **Rollback:** delete the extra assets.
- **Effort:** L · **Depends on:** D17, P1.20 · **Owner:** Sebastien Rousseau

#### P1.22. Signed and immutable releases

- **Problem:** F56.
- **Change:** keep provenance on every release (Signed-Releases reaches 10 when the last five releases all carry it, at 0.0.23 by Inferred count); if D19 is B, create releases as drafts, audit, publish, and enable immutable releases.
- **Files:** `.github/workflows/release.yml`.
- **Interface:** none.

```sh
gh api repos/sebastienrousseau/oxml/immutable-releases --jq .enabled
```

- **Test first:** Scorecard Signed-Releases is 8 today: the 0.0.18 release carries no provenance. `immutable-releases` answers `false` on all 8.
- **Done when:** Signed-Releases 10 on all 7 crates and `immutable-releases` answers `true`.
- **Gate:** `Scorecard analysis`.
- **Breaking:** none.
- **Rollback:** disable immutable releases (published ones stay immutable: irreversible per release).
- **Effort:** S · **Depends on:** D19 · **Owner:** Sebastien Rousseau

#### P1.23. Packaging channels

- **Problem:** F62.
- **Change:** `pkg/generate.py` in the three programs writes the deb, rpm, Homebrew, Nix and Arch recipes from the release's own version and checksums, and CI checks them. Left: a Homebrew tap and npm for oxml-wasm (D18); each registry account is the owner's.
- **Files:** `pkg/`, `.github/workflows/ci.yml`; a tap repository.
- **Interface:** install commands per channel.

```sh
brew install sebastienrousseau/tap/oxml-cli   # if D18 picks Homebrew
```

- **Test first:** `https://registry.npmjs.org/oxml-wasm` answers 404 and no tap exists.
- **Done when:** two channels install the 0.0.25 binaries in CI.
- **Gate:** `Packaging`.
- **Breaking:** none.
- **Rollback:** remove the formula or package; published npm versions cannot be reused.
- **Effort:** L · **Depends on:** P1.21 · **Owner:** Sebastien Rousseau

#### P1.24. Proof pages generated from CI

- **Problem:** F48, F49.
- **Change:** core CI publishes JSON artefacts (W3C counts, XSD counts, fuzz targets, dependency count, bench ratios and any P1.8 figure); the site build reads them and stamps each number with date and link; `.md` endpoints for every page; the benchmarks page shows rows oxml loses.
- **Files:** core `.github/workflows/ci.yml` (artefact upload), site `scripts/fetch_proof.py`, `content/{benchmarks,conformance,security}.md`, `scripts/generate_llms.py`.
- **Interface:** a `proof.json` schema shared by core and site.

```json
{"w3c_xml": {"passed": 2557, "decided": 2557, "date": "2026-12-04", "commit": "550e7c9"}}
```

- **Test first:** a site build test that fails when a proof number lacks a date or source.
- **Done when:** every number on the proof pages comes from `proof.json` of a tagged release; `/index.md` returns 200.
- **Gate:** site `make check` and the proof schema test.
- **Breaking:** none.
- **Rollback:** fall back to the last committed `proof.json`.
- **Effort:** M (2 weeks, v1 estimate) · **Depends on:** P1.16, P2.2 · **Owner:** Sebastien Rousseau

#### P1.33. L3 checks in every member

- **Problem:** F92, F93, F94. On `main` only oxml declares L3. The satellites have no reproducible-build check, no API check, no container built in CI and no README snippet run.
- **Change:** `scripts/reproducible.sh` builds the crate twice and compares the bytes; `scripts/check-api.sh` fails on an API break the CHANGELOG does not announce; `scripts/test-readme-snippets.py` runs the README's install and Quick Start; a `devcontainer` job builds the container. The same files in each member. The audit tool (code-portfolio-compliance 0.0.7, not released) also reads websites, checks run through `make`, and family manuals. Left: running the jobs for the first time.
- **Files:** `scripts/`, `.github/workflows/ci.yml`, `.compliance.yml` in each crate.
- **Interface:** none.

```sh
make check
```

- **Test first:** the portfolio audit reports each satellite's `main` below L3.
- **Done when:** the audit reports L3 for all 7 crates and every job is green on `main`.
- **Gate:** the jobs named above, required under P1.15.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.1. Bounded-by-construction contract

- **Problem:** "every path bounded by one `Limits`" sets oxml apart only if it is true and can be checked (F69, F70, F71, F75).
- **Change:** an ADR, and `docs/SECURITY-MODEL.md` rewritten as a table of every recursive or expanding path, the `Limits` field that bounds it, and the test, fuzz target or Kani proof that holds it. The table is generated and checked in CI. A Cyber Resilience Act page on oxmllib.com gives the SBOM, provenance, advisory process and support period.
- **Files:** `docs/SECURITY-MODEL.md`, an ADR, a site page.
- **Interface:** none.
- **Test first:** a generator that lists a path with no `Limits` field fails.
- **Done when:** the table is generated and checked in CI and the page is live before 2027-12-11.
- **Gate:** the generated-table check.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** P0.6 · **Owner:** Sebastien Rousseau

#### P2.2. Differential XPath harness

- **Problem:** no differential check exists, and XPath fuzzing draws from `const EXPRS` (`fuzz/fuzz_targets/xpath_eval.rs:28`) (F23, F24).
- **Change:** use the XPress method (Li and Rigger, ICSE 2024), a peer-reviewed method that found real bugs in libxml2, Saxon and BaseX: generate a document and target-node-directed queries; a `conformance/xpath-diff` binary that generates expressions from the grammar (bounded depth) over a document corpus and compares oxml with libxml2 (`xmllint --xpath`, run as a subprocess in CI only), or sxd-xpath, BaseX or Saxon HE if approved; a known-differences file with a reason per entry; extend `xpath_eval` fuzzing to generated expressions.
- **Files:** `conformance/src/bin/xpath_diff.rs`, `conformance/baselines/xpath-diff.tsv`, `fuzz/fuzz_targets/xpath_eval.rs`.
- **Interface:** none in the library; a new CI job.

```sh
cargo run -p oxml-conformance --bin xpath-diff -- --cases 20000 --seed 1
```

- **Test first:** run the harness against 0.0.9 (pre-fix) and see it report the `//a[1]` difference; then against `main`.
- **Done when:** zero unexplained differences over 20,000 generated cases; every known difference cites the specification section.
- **Gate:** a required `XPath differential` job.
- **Breaking:** none; a bug it finds may change output (CHANGELOG under Changed).
- **Rollback:** remove the job.
- **Effort:** M (5 days, v1 estimate) · **Depends on:** reference tool approval (AGENTS.md 11) · **Owner:** Sebastien Rousseau

#### P2.3. Function registry, streaming XPath subset, event writer, LSP hooks

- **Problem:** functions dispatch through a compile-time enum with no extension point; no streaming XPath for oxml-cli and oxml-mcp; no event writer; no incremental re-parse for oxml-lsp.
- **Change:** a `FunctionRegistry` consulted by `EvalContext`; `XPath::is_streamable` and `StreamMatcher`; `stream::Writer`; re-parse hooks; each ships with a consumer in the family.
- **Files:** `crates/oxml/src/xpath/{context,functions}.rs`, `stream/writer.rs`.
- **Interface:**

```rust,ignore
EvalContext::new().with_functions(&registry)
```

- **Test first:** a test registering `ext:upper()` that fails to compile today.
- **Done when:** oxml-cli uses `StreamMatcher` for `--stream`; oxml-lsp uses the re-parse hooks.
- **Gate:** feature powerset and consumer tests.
- **Breaking:** none (additive).
- **Rollback:** remove before 0.1.
- **Effort:** L · **Depends on:** P2.2 · **Owner:** Sebastien Rousseau

#### P2.4. Weekly cargo-mutants and a `wasm32` check

- **Problem:** F89: no mutation testing, and no `wasm32` build in the core's CI.
- **Change:** weekly cargo-mutants on `tree`, `xpath` and `serialise`, with a committed missed-mutant baseline that only shrinks; a `wasm32-unknown-unknown` `cargo check` in core CI. cargo-mutants needs approval under AGENTS.md 11.
- **Files:** `.github/workflows/`, a missed-mutant baseline file.
- **Interface:** none.
- **Test first:** a mutant that no test kills shows up in the first run.
- **Done when:** both jobs run and the baseline has shrunk once.
- **Gate:** the weekly job; the `wasm32` check.
- **Breaking:** none.
- **Rollback:** remove the jobs.
- **Effort:** S · **Depends on:** tool approval · **Owner:** Sebastien Rousseau

#### P2.5. WASI 0.3 component, optional

- **Problem:** a sandboxed host cannot load oxml as a component. No finding: nobody has asked.
- **Change:** a `wasm32-wasip3` build of oxml-wasm.
- **Files:** oxml-wasm `Cargo.toml`, `.github/workflows/`.
- **Interface:** a component world, to be designed with the host that asks.
- **Test first:** not written until a host asks.
- **Done when:** that host runs it.
- **Gate:** a build job.
- **Breaking:** none.
- **Rollback:** remove the target.
- **Effort:** not estimated · **Depends on:** P2.14, a host asking · **Owner:** Sebastien Rousseau

#### P2.6. C14N 1.0, 1.1 and Exclusive

- **Problem:** regulated pipelines (ISO 20022, PEPPOL, SAML) need canonicalisation before signature verification; oxml has none (`grep -ri c14n` finds only XPath "canonical" rendering, Read 2026-12-04).
- **Change:** `oxml::c14n` over the tree and serialiser; signature verification through `xml-sec` (D3 option A), possibly as a separate crate; a consumer such as an oxml-cli `canonicalise` command.
- **Files:** `crates/oxml/src/c14n/*` or a new `oxml-c14n` crate.
- **Interface:**

```rust,ignore
pub fn canonicalise(doc: &Document, root: NodeId, mode: C14nMode, out: &mut impl Write) -> Result<(), C14nError>;
```

- **Test first:** the W3C C14N test vectors; all fail today (no module).
- **Done when:** 100% of the W3C C14N vectors pass with the denominator published.
- **Gate:** a C14N conformance job.
- **Breaking:** none (additive).
- **Rollback:** remove the module or crate before 0.1.
- **Effort:** L · **Depends on:** D2, D3 · **Owner:** Sebastien Rousseau

#### P2.7. Graft a subtree from another document

- **Problem:** no way to copy a subtree between documents; the easy implementation silently adopts the target's prefix bindings and changes meaning.
- **Change:** `Document::graft` interns names and namespaces from the source and re-prefixes on collision so URIs are preserved.
- **Files:** `crates/oxml/src/tree/mutate.rs`, `tree/names.rs`, `tests/tree_mutation.rs`, `fuzz/fuzz_targets/mutate.rs`.
- **Interface:**

```rust,ignore
pub fn graft(&mut self, parent: NodeId, source: &Document, root: NodeId) -> Result<NodeId, NodeError>;
```

- **Test first:** graft a subtree declaring `xmlns:p="urn:a"` under a parent where `p` means `urn:b`; assert every grafted node keeps `urn:a`. Fails today (no method).
- **Done when:** the test passes; the mutate fuzzer grafts between two documents and the round-trip invariant holds.
- **Gate:** `tree_mutation.rs`, `Fuzz (mutate)`.
- **Breaking:** none (additive).
- **Rollback:** remove before 0.1.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.8. oxml-serde

- **Problem:** no serde path from XML to Rust types; it must not enter the core (D9).
- **Change:** a new crate depending on oxml, joining the lockstep family.
- **Files:** a new repository `oxml-serde`.
- **Interface:**

```rust,ignore
pub fn from_subtree<T: DeserializeOwned>(doc: &Document, root: NodeId) -> Result<T, Error>;
```

- **Test first:** round-trip a struct with attributes, text and repeated children.
- **Done when:** published in lockstep with the family.
- **Gate:** its own CI on the family template.
- **Breaking:** none.
- **Rollback:** yank; no core impact.
- **Effort:** M · **Depends on:** D4 · **Owner:** Sebastien Rousseau

#### P2.9. xmlschema: redefine and substitution groups

- **Problem:** F63.
- **Change:** enforce `xs:redefine` and substitution groups; ratchet the XSD baseline upward.
- **Files:** xmlschema `src/`, `conformance/baselines/`.
- **Interface:** `support::unsupported()` reports fewer constructs.

```rust,ignore
xmlschema::support::unsupported(&schema) // no longer lists substitutionGroup
```

- **Test first:** a W3C test using `substitutionGroup` that fails today.
- **Done when:** the decided pass rate rises and the baseline is updated in the same commit.
- **Gate:** `W3C XSD conformance`.
- **Breaking:** documents previously accepted may be rejected (output-stability rule): listed in the CHANGELOG.
- **Rollback:** revert.
- **Effort:** L · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.10. The 28 undecided W3C XML tests

- **Problem:** F64.
- **Change:** decide per group: support namespace-off parsing, Namespaces 1.1, or more encodings, or record each as a feature boundary in an ADR.
- **Files:** `crates/oxml/src/`, `docs/CONFORMANCE.md`, an ADR.
- **Interface:** possibly a parse option for namespace processing.

```text
overall  2585 decided  (target), or 2557 with the boundary recorded
```

- **Test first:** the conformance harness counts 28 unsupported today.
- **Done when:** each of the three groups is supported or covered by a merged ADR.
- **Gate:** `W3C conformance`.
- **Breaking:** none if options are additive.
- **Rollback:** revert.
- **Effort:** M per group · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.11. oxml-mcp: streaming checks and a document handle

- **Problem:** `xml_check` and `xml_inspect` parse the whole tree; every call re-parses its document.
- **Change:** stream `xml_check` and `xml_inspect`; add an opt-in handle with bounded server-side state.
- **Files:** oxml-mcp `src/`, `docs/TOOL-DESIGN.md`, threat model.
- **Interface:** a new optional tool argument.

```json
{"name": "xml_query", "arguments": {"handle": "h1", "xpath": "count(//record)"}}
```

- **Test first:** a document larger than the configured memory budget fails `xml_check` today.
- **Done when:** that document passes `xml_check`, and passmcp stays green.
- **Gate:** passmcp job, `Test (*)`.
- **Breaking:** none (opt-in).
- **Rollback:** remove the argument.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.12. oxml-cli: streaming check, exit statuses, document namespaces

- **Problem:** `check` holds the tree; a broken schema and a non-conforming document share exit status 1; `--ns` cannot adopt the document's bindings.
- **Change:** stream `check`; a distinct status for schema errors; an opt-in flag for document bindings.
- **Files:** oxml-cli `src/`, generated manpage.
- **Interface:**

```sh
oxml validate --schema bad.xsd doc.xml; echo $?   # a new status for a broken schema
```

- **Test first:** a test expecting the new status fails today.
- **Done when:** tests pass and the manpage lists the statuses.
- **Gate:** `Test (*)`.
- **Breaking:** yes for scripts matching status 1 on schema errors: CHANGELOG entry.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** P1.20 · **Owner:** Sebastien Rousseau

#### P2.13. oxml-lsp: incremental sync, schema diagnostics, completion

- **Problem:** full reparse per change; no schema diagnostics or completion.
- **Change:** measure reparse cost first, then incremental sync if warranted; schema-aware diagnostics through xmlschema; completion from the schema.
- **Files:** oxml-lsp `src/`, `Cargo.toml`.
- **Interface:** server capabilities.

```json
{"textDocumentSync": 2, "completionProvider": {}}
```

- **Test first:** a schema-invalid document produces no diagnostic today.
- **Done when:** that diagnostic appears and completion returns schema names.
- **Gate:** `Test (*)`.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** L · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.14. oxml-wasm: node handles

- **Problem:** a follow-up question about a matched node re-queries from the root.
- **Change:** opaque node handles accepted by later calls.
- **Files:** oxml-wasm `src/`.
- **Interface:**

```js
const [h] = doc.select("//record[1]"); doc.selectFrom(h, "@id");
```

- **Test first:** a `wasm_bindgen_test` calling `selectFrom` fails today.
- **Done when:** it passes under `wasm-pack test --node`.
- **Gate:** `Build for WebAssembly`, `Test (*)`.
- **Breaking:** none (additive).
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.15. oxml-json: number fidelity, streaming reader, borrowed parsing

- **Problem:** integers beyond 2^53 change value; no streaming reader; borrowed parsing unmeasured.
- **Change:** a type that says when a number is not exact; a streaming reader; a paired owned and borrowed benchmark before any lifetime change.
- **Files:** oxml-json `src/`, `benches/parse.rs`.
- **Interface:**

```rust,ignore
pub enum Json { Number(f64), /* plus an exactness signal, shape to be decided */ }
```

- **Test first:** `2^53 + 1` round-trips to a different value today.
- **Done when:** the round-trip test passes or the loss is reported by type.
- **Gate:** `Test (*)`, `Fuzz (parse)`.
- **Breaking:** yes if `Json` changes: CHANGELOG and deprecation entry.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.16. Site experience: homepage, playground, starter gallery

- **Problem:** plan v1's homepage order and component list are not fully in place; design direction decided (D5 option B).
- **Change:** under D5 option B, apply the homepage order and components (code block with copy and run, URL-synced tabs, limitation callouts, status badges, proof cards) on the current theme; a starter gallery; one-line MCP install configs. Under option A, add the dark editorial tokens after P1.24 holds.
- **Files:** `content/index.md`, `content/playground.md`, `_layouts/*`.
- **Interface:** playground URL fragment format.

```text
https://oxmllib.com/playground/#x=<deflate-base64>&q=<xpath>
```

- **Test first:** a timed "install and run a query" script with 5 testers; record today's time.
- **Done when:** 5 of 5 testers install and query in under 2 minutes; P7 budgets still met.
- **Gate:** Lighthouse CI (budgets), axe.
- **Breaking:** none.
- **Rollback:** revert layout commits.
- **Effort:** L (3 weeks, v1 estimate) · **Depends on:** P1.19, P1.24, D5 · **Owner:** Sebastien Rousseau

#### P2.17. Site authority and freshness

- **Problem:** no external adoption; French pages have no freshness guard.
- **Change:** a libxml2 migration post; listings in This Week in Rust, awesome-rust and lib.rs categories (prepared for the owner to send, AGENTS.md 1.8); a translation check (each French page records its English source commit); a monthly ten-question AI-answer log in section 1.
- **Files:** `content/blog/*`, `content/fr/*` front matter, `scripts/check_translations.py`.
- **Interface:** none.

```sh
python3 scripts/check_translations.py --fail-on-stale
```

- **Test first:** the translation check reports stale pages today (no source commit recorded).
- **Done when:** a first external reverse dependency on crates.io; the translation check is green; three monthly AI-answer entries logged.
- **Gate:** translation check in `make check`; monthly review.
- **Breaking:** none.
- **Rollback:** not applicable (content).
- **Effort:** M, then monthly · **Depends on:** P1.24 · **Owner:** Sebastien Rousseau

### Release Map

Targets are Inferred, at one release about every two weeks. The error model moved from 0.0.23 to 0.0.24, and later work moved with it, because the fast path and the L3 work fill 0.0.23.

| Release | Phase | Items | Breaking | Categories Lifted | Target |
| --- | --- | --- | --- | --- | --- |
| 0.0.20 to 0.0.22 | P0, P1 | P0.1 to P0.5, P0.8 to P0.16, P1.5 | Yes: fallible XPath entry points bounded by default (0.0.22) | Security and Supply Chain | released 2026-12-05 to 2026-12-11 |
| 0.0.23 | P0, P1 | P1.4, P1.8, P1.33, and most of P1.10, P1.11, P1.14, P1.18, P1.20, P1.21, P1.23 and P1.17 | Paths only: `doc/` becomes `docs/` | Performance and Resources; Product, DX and Observability | next |
| Any time, by the owner | P0, P1 | P0.6, P0.7, P0.17, P1.12, P1.13, P1.15, P1.22 | No | Security and Supply Chain | 2027-01 |
| 0.0.24 | P1 | P1.2, P1.3, P1.9, P1.16, P1.19 | Yes: the error API | Product, DX and Observability; Architecture and Features | 2027-01 |
| 0.0.25 | P1 | P1.1, P1.6, P1.9 | Yes: trees for entities with markup, and defaulted attributes | Architecture and Features | 2027-02 |
| 0.0.26 | P1, P2 | P1.7, P1.24, P2.2, P2.4 | No | Verification and Reliability | 2027-02 |
| 0.0.27 | P2 | P2.1, P2.3, P2.7, P2.9, P2.10 | Possible: documents xmlschema accepted may be refused | Security and Supply Chain; Architecture and Features | 2027-03 |
| 0.0.28 onward | P2 | P2.11, P2.12, P2.13, P2.14, P2.15, P2.16 and P2.17, one member a release; P2.5, P2.6 and P2.8 if a decision or a user asks | P2.12 and P2.15 possible | Product, DX and Observability | after 2027-03 |

**This week:** push `feat/v0.0.23` in every member; read the first CI run of the new jobs in each member; move ssg, staticdatagen and wiserone off affected versions.

## 8. Risks and Trade-offs

| Risk or Trade-off | Likelihood | Impact | Mitigation | Trigger to Act |
| --- | --- | --- | --- | --- |
| Someone stays on an affected oxml: `cargo audit` does not flag F77 until rustsec/advisory-db#3737 merges | High | High | P0.17; a note to genet-static-dom's author for the owner to send | Any reverse dependency below 0.0.22 |
| `SCORECARD_TOKEN` expires on 2027-03-03 | High | Low | Renew it in February 2027 | 2027-02-15, or Branch-Protection -1 on any run |
| The old crates.io token is used before it is revoked | Low | High | P0.7 | A publish that did not come from `release.yml` |
| New release jobs fail on their first run and block 0.0.23 | High | Medium | The container, deb and static Linux builds could not run on the development machine; read the first run before tagging | A red `binaries`, `devcontainer` or `packages` job |
| One member's release is held back and lockstep breaks (D1) | Medium | Medium | Merge all eight before the first tag; tag oxml, then xmlschema, then the rest | A 0.0.23 tag while any member's CI is red |
| Links from outside break when `doc/` becomes `docs/` | Medium | Low | One release for every member; the CHANGELOG names the move | A report of a dead link |
| P1.1 changes the tokeniser and could break conformance | Medium | High | The W3C ratchet, stream and tree agreement, the round trip, and characterisation tests first | Any W3C test lost |
| Breaking releases follow each other (0.0.22, 0.0.24, 0.0.25) | High | Medium | Each is announced with its migration, and CI refuses an unannounced break | A user reports churn |
| The differential harness finds many differences | Medium | Medium | A file of known differences with reasons; required only once clean | More than 20 unexplained |
| One maintainer | High | High | Runnable gates, `AGENTS.md` and `DEVELOPMENT.md` in every member, this plan | No release for 30 days |
| Package channels add work to every release | Medium | Medium | Recipes generated from the release build; few channels (D18) | A channel one release behind |
| Deferred work starts with nobody asking | Low | Medium | C14N, serde, WASI and Schematron each wait for a decision or a user | A branch with no issue behind it |

## 9. Not to Build

- **Cut** SIMD intrinsics and `std::simd`: they need `unsafe` or nightly Rust, and P1.4 got most of the gain with ordinary integers.
- **Cut** succinct tree indexes and raw pre-filters: no benchmark shows the arena is the limit, and no member needs them.
- **Cut** an `ns_map!` macro: `compile_with_namespaces` already takes a slice (D10).
- **Cut** a family layout script: the portfolio audit already compares every member with the same list (P1.14).

**Unchanged and still out of scope:** XSLT and XPath 2.0 or 3.1 (D12); recovery from malformed documents; racing quick-xml on raw streaming speed; fetching anything from the parser; editing tools in oxml-mcp, which would change its threat model; HTML5 and a C API; telemetry; a paid tier (D2); more site languages until a named reviewer exists; carousels, 3D heroes and chat widgets on the site.

## 10. Definition of Done

The plan is complete when:

- every Engineering Scorecard category and every Repository Standard category meets its 10/10 bar on the default branch;
- every bar's gate is a required status check;
- the last two releases kept every category (no waivers);
- every claim in the README and docs points to the test or benchmark that proves it;
- the ceilings in section 5 are lifted or still recorded with their reason.

## 11. Method and Evidence

- **Read:** plan version 6 and this file's version 5; `CHANGELOG.md`, `docs/`, `crates/oxml/src`, `fuzz/`, `scripts/` and `.github/workflows/` at `8bb6e2a`; each satellite's manifest, workflows and documents at its `main`; the site at `4a80968`; on 2026-12-30.
- **Not done:** no benchmark was run, so the ratios are those recorded on 2026-12-10. The container images, the deb package and the static Linux builds cannot be built on the development machine and have not run anywhere. The provenance step of the site's deploy runs on `main` only, so it has not run either. Stars, market dates and research were carried over. Lighthouse and assistive technology were not run.

| Command | Result | Date |
| --- | --- | --- |
| `gh release view`, `gh pr list`, `gh issue list`, alerts API (8 repositories) | figures in section 1 | 2026-12-30 |
| `gh api .../branches/main/protection` (7 crates) | 34, 18, 18, 18, 19, 19 and 20 required checks; the pull request rules differ (F99) | 2026-12-30 |
| `curl https://crates.io/api/v1/crates/oxml/reverse_dependencies` | 10 crates, 4 of them on affected versions | 2026-12-30 |
| `curl -sI https://oxmllib.com/`; the Pages API for the site | 200 from the Worker; 404, no Pages site | 2026-12-30 |
| `bash scripts/gate.sh` in each member's `feat/v0.0.23` | All green in the 7 crates, xmlschema with the W3C schema suite; oxmllib.github.io has `make verify` and `make check` instead, both passing | 2026-12-30 |
| `audit_compliance.py` (code-portfolio-compliance, 0.0.7 in progress) on each member's `feat/v0.0.23` | L3 for all 8, nothing missing | 2026-12-30 |
| `python3 scripts/check_plan.py docs/IMPLEMENTATION-PLAN.md` | pass | 2026-12-30 |

## 12. Family Members

| Repository | Role | Latest Release | Plan Coverage |
| --- | --- | --- | --- |
| `sebastienrousseau/oxml` | lead: parser, tree, streaming, XPath | v0.0.22 | this plan |
| `sebastienrousseau/oxml-cli` | command line | v0.0.22 | P1.20, P1.21, P1.23, P2.12 |
| `sebastienrousseau/oxml-json` | JSON for the servers | v0.0.22 | P1.13, P2.15 |
| `sebastienrousseau/oxml-lsp` | language server | v0.0.22 | P1.20, P1.21, P2.13 |
| `sebastienrousseau/oxml-mcp` | MCP server | v0.0.22 | P1.12, P1.20, P1.21, P2.11 |
| `sebastienrousseau/oxml-wasm` | WebAssembly bindings | v0.0.22 | P1.23, P2.14 |
| `sebastienrousseau/oxmllib.github.io` | oxmllib.com | v0.0.22 | P1.16, P1.17, P1.19, P1.24, P2.16, P2.17 |
| `sebastienrousseau/xmlschema` | XSD validation | v0.0.22 | P1.33, P2.9 |

## 13. Sources

Repository facts were read on 2026-12-30 with git, gh and the native tools. Research is cited in section 4.

- Verified: OpenSSF Scorecard API, <https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/oxml>
- Verified: crates.io API, <https://crates.io/api/v1/crates/oxml>
- Verified: GHSA-ccjf-58vf-f66c, <https://github.com/sebastienrousseau/oxml/security/advisories/GHSA-ccjf-58vf-f66c>
- Verified: GHSA-jxm2-mmgm-ggm5, <https://github.com/sebastienrousseau/oxml/security/advisories/GHSA-jxm2-mmgm-ggm5>
- Verified: RustSec pull requests, <https://github.com/rustsec/advisory-db/pull/3732> and <https://github.com/rustsec/advisory-db/pull/3737>
- Read: plan version 6, <https://claude.ai/artifact/L52qsxSRpgJjSHykbCRhmY>
- Read: the portfolio's `AGENTS.md`, `REPO-STANDARD.md`, `WEBSITE-STANDARD.md` and plan template
- Claimed: dates for the Cyber Resilience Act, e-invoicing and WASI 0.3, checked by plan version 5 on 2026-12-08 and not again
- Unverified: whether the old crates.io token has been revoked; only the owner can see it

## 14. Plan History

| Plan Version | Date | Change |
| --- | --- | --- |
| 1 | 2026-11-29 | First plan, from the audit at `1f850d9`, v0.0.13; merged the 2026-10-06 audit, the ergonomics check and the 2026-10-05 site plan |
| 2 | 2026-12-04 | Moved to `docs/IMPLEMENTATION-PLAN.md`; re-checked at `550e7c9`, v0.0.19; merged the satellites' roadmaps. The draft's decisions D1 to D15 became D2, D16 to D22, D1 and D23 to D28; its findings became F53 to F68 or merged into earlier ones |
| 3 | 2026-12-05 | The owner's decisions D2 to D7, D16 to D22 and D29 |
| 4 | 2026-12-05 | Status after 0.0.20 on all 8 members |
| 5 | 2026-12-08 | Audit at `923fe01`: F69 to F91, the five-category score of 5.4, D30, the security items, the input-frame tokeniser, the error model and the fast path |
| 6 | 2026-12-09 | Reformatted on the claude.ai page; items renumbered P0, P1 and P2 with their earlier WP-IDs in brackets; D31 |
| 7 | 2026-12-30 | Re-checked at `8bb6e2a`, v0.0.22, and written back to this file on the current template. Added P0.17, P1.33, F92 to F101 and D32; settled D31; P1.4, P1.5 and P1.8 Done; engineering 5.4 to 6.8; 0.0.23 now carries L3, and the error model moved to 0.0.24. ADR 0012 records the decisions |
