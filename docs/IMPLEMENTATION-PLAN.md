<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<!--
Implementation plan template. Global rules: see ~/Code/AGENTS.md (section 13,
"Implementation plans") and ~/Code/REPO-STANDARD.md (the scorecard and rubric
this plan scores against).

One plan per repository, or one per product family when the members release
together (rlg and its satellites, the pain001 family, the *-config packages).
The plan's source of truth is docs/IMPLEMENTATION-PLAN.md in the repository it
governs; the claude.ai web artifact of the same name is a rendered view of it,
updated in the same session as the file.

Rules baked into this shape:
  - Keep every section and its order. A section that does not apply stays, with
    one line: "This section does not apply: <reason>." Never delete it.
  - Title: exactly "{{PROJECT}} Implementation Plan". The H1, the artifact title
    and the <title> element are the same string. No slogans, metaphors, "10/10",
    "&", arrows or em dashes in the title.
  - Dates are ISO 8601 (2026-11-29). Every number carries its source (a command,
    a file:line, a URL) and the date it was measured.
  - One scoring scale: 0 to 10 per category, scored with the REPO-STANDARD.md
    rubric. Unmeasured means excluded from the average, never a 10, and a
    score that rests on trust instead of a gate caps at 8.
  - One state vocabulary for every work item and phase:
    DONE, PARTIAL, NEXT, OPEN, BLOCKED, DROPPED. Each state cell cites evidence
    (PR, tag, commit, command output) or says what blocks it.
  - One severity scale for findings: CRITICAL, HIGH, MEDIUM, LOW.
  - One provenance label per claim: VERIFIED (reproduced by running it),
    READ (confirmed in source or docs at the pinned commit), CLAIMED (stated by
    someone else, not yet checked), INFERRED (a reasoned estimate, labelled so).
  - Status is a dated log, newest first, never paragraphs appended at the end.
    The plan is rewritten in place, never stacked as v1, v2, v3 on one page;
    earlier versions live in git history and in section 15.
  - A plan replaced by another carries the superseded banner at the top and a
    link to its successor until it is deleted.
  - Write like the README tone invariants (AGENTS.md 7.2): active voice,
    concrete claims, no marketing, no filler adjectives, no fabricated metrics.
    Never use the em dash character; use commas, colons or parentheses.
  - Re-verify before acting on anything older than 30 days.
Fill every {{PLACEHOLDER}} from real evidence, then delete this comment's
instructions only in the rendered artifact, never in the repository copy.
-->

# oxml Implementation Plan

| Field | Value |
| --- | --- |
| Status | Draft |
| As of | 2026-12-08 |
| Baseline | `sebastienrousseau/oxml` at `1afd3e0`, tag `v0.0.21` (published 2026-12-08; the six satellites and the site are on 0.0.20); plan v5 audit at `923fe01` |
| Scope | The oxml lockstep family: oxml (core), oxml-json, oxml-wasm, xmlschema, oxml-cli, oxml-lsp, oxml-mcp and oxmllib.github.io (oxmllib.com) |
| Owner | Sebastien Rousseau |
| Next review | At the 0.0.22 release or 2027-01-04, whichever comes first |
| Plan version | 5 (history in section 15) |
| View | <https://claude.ai/artifact/L52qsxSRpgJjSHykbCRhmY> |

## 1. Status

### Status on 2026-12-08 (after the oxml 0.0.21 security release)

oxml 0.0.21 is a security-only release. It fixes F69, F70, F71, F73
and F76 (exponential ATTLIST-default checking, quadratic entity
expansion, recursive serialiser overflow and the stream's
duplicate-attribute check), published with advisory
GHSA-ccjf-58vf-f66c. Because oxml took 0.0.21 for that release, the
six satellites ship 0.0.21 as the M11 release, which restores
lockstep; oxml's own M11 files ship in 0.0.22, the next release of
the whole family. Every milestone from M12 on moves up one release
(M12 is 0.0.23, M17 is 0.0.28 onward). The plan v5 audit (section 6,
F69 to F90) re-scored C10 from 9 to 4 and C11 from 6 to 4, so the
average falls from 6.4 to 5.9.

| Measure | Value | How it was measured |
| --- | --- | --- |
| Release | oxml 0.0.21 (security only): crates.io 20:00:55 UTC, GitHub release with checksums, SBOM and provenance 20:01:29 UTC, 2026-12-08; signed tag `v0.0.21` on `1afd3e0` | crates.io and GitHub release metadata, 2026-12-08 (VERIFIED) |
| Advisory | GHSA-ccjf-58vf-f66c, severity high, CWE-407, CWE-674 and CWE-776; affected `>= 0.0.4, <= 0.0.20`, patched 0.0.21; published 20:01:55 UTC. CVE requested, no ID assigned yet. RUSTSEC: rustsec/advisory-db#3732 open | GitHub advisory page; advisory-db pull request, 2026-12-08 (VERIFIED) |
| Tag signing key | the workstation ED25519 key `SHA256:6ikFVl77...`, added to `.github/allowed_signers` by oxml PR #119 (merged as `1afd3e0`) | signed tag `v0.0.21` and PR #119, 2026-12-08 (VERIFIED) |
| Lockstep | broken until the satellites follow: oxml at 0.0.21; oxml-json, oxml-wasm, xmlschema, oxml-cli, oxml-lsp, oxml-mcp and the site at 0.0.20 | plan v5 status, 2026-12-08 (VERIFIED); the satellites' release PRs below are still open |
| Satellite 0.0.21 release PRs | open: oxml-cli #96, oxml-json #53, oxml-lsp #87, oxml-mcp #130, oxml-wasm #97, xmlschema #102, each with the M11 files. oxml-json, xmlschema and oxml-wasm also carry the 0.0.21 prepare commit; oxml-lsp, oxml-cli and oxml-mcp get it once oxml-json and xmlschema 0.0.21 are on crates.io. oxml-lsp #86 (signing key) merged 2026-12-08 21:34 UTC | GitHub pull requests of each repository, 2026-12-08 (VERIFIED) |
| oxml hygiene | 0 open Dependabot, code-scanning and secret-scanning alerts, issues and PRs; every workflow on `main` (`1afd3e0`) passed; `cargo audit` and `cargo fmt --check` clean | `gh api`, `gh run list`, 2026-12-08 (VERIFIED) |
| oxml `feat/v0.0.22` (local) | gate all green; carries WP-SEC1 (iterative), F74, F77, F78, WP-SEC4, WP-SEC5, and oxml's WP-SC2 and WP-G2 files | `bash scripts/gate.sh`; `git log --oneline 1afd3e0..feat/v0.0.22` (seven commits, `864c4d0` to `a5063c4`), 2026-12-08 (VERIFIED) |
| Tests (oxml) | 682 tests and 35 doctests on `feat/v0.0.22`; 669 and 35 at `923fe01`, 675 at 0.0.21 | gate run, 2026-12-08 (VERIFIED); plan v5 for the earlier figures |
| Fuzzing (oxml) | 9 targets on `feat/v0.0.22` (new: `dtd_grammar`); two 3-minute runs, 1.04M and 1.67M executions, clean; the parse round trip holds on all 1,938 accepted W3C documents | `ls fuzz/fuzz_targets`; local `cargo fuzz` runs, 2026-12-08 (VERIFIED) |
| Stream memory (F77) | 200,000 unique names: 84 MB before, 1.1 MB after; name table and entity cache bounded at 4,096 entries | local probe on `feat/v0.0.22`, 2026-12-08 (VERIFIED) |
| Category average | 5.9 / 10 (15 categories; C10 9 to 4, C11 6 to 4); the five-category audit view gives 5.4 | Section 7, re-scored 2026-12-08 at `923fe01` (plan v5); not re-scored after 0.0.21 |
| crates.io downloads, oxml | 14,858 all time (13,038 at the v5 audit) | `https://crates.io/api/v1/crates/oxml`, 2026-12-08 (VERIFIED) |
| Complexity backlog (oxml) | 20 functions over a ceiling on `feat/v0.0.22` (22 at plan v4) | `tail -n +2 complexity-baseline.tsv \| grep -c .`, 2026-12-08 (VERIFIED) |

| Milestone or work item | State | Evidence | What is left |
| --- | --- | --- | --- |
| v1 M0 hygiene (WP-H1, WP-H2, WP-H3) | DONE | 0 Dependabot and 0 vulnerability alerts on all 8 (2026-12-05, VERIFIED) | Nothing |
| v1 M1, M3, M5 | DONE | as in plan v1 (WP-M1, WP-T1, WP-R0) | Nothing |
| v1 M2 XPath proof | PARTIAL | semantics shipped 0.0.10 (WP-X1); no differential harness (F23) | WP-X2, WP-A2 |
| v1 M4 streaming core | PARTIAL | `Core` at `stream/machine.rs:107` (WP-S1 DONE); no `futures-io` (F27) | WP-S2, WP-P1, WP-B1, WP-A1 |
| v1 M6 differentiators | PARTIAL | none in `crates/oxml/src` (READ 2026-12-04); D2 option D defers C14N (WP-C1), D30 open | WP-C2 (function registry) |
| v1 M7 ergonomics | PARTIAL | no `fn graft` (VERIFIED `grep`, 2026-12-04) | WP-E1, WP-E2 |
| v1 M8 oxmllib.com | PARTIAL | F41 fixed, `SoftwareSourceCode` JSON-LD live; F42 to F49 partly open (section 6) | WP-W0 to WP-W4, WP-W7 |
| v1 M9 layout, packaging, governance | PARTIAL | split into WP-D2, WP-G2, WP-G3, WP-SC2, WP-SC4, WP-I1, WP-I2, WP-K1; WP-SC2 and WP-G2 done for oxml on `feat/v0.0.22` | All but oxml's WP-SC2 and WP-G2 |
| M10 (WP-F1, WP-R2, WP-W5, WP-P2, WP-SC5) | DONE | released in 0.0.20 on all 8 members, 2026-12-05 (VERIFIED) | Delete the superseded `doc/ROADMAP.md` files after 2027-03-04 |
| M10 / WP-SC1 unused registry token | PARTIAL | `CARGO_REGISTRY_TOKEN` deleted from all 7 crate repositories (2026-12-05, VERIFIED) | Owner revokes the token on crates.io; F68 changelog wording |
| Security release / WP-SEC1 bound DTD entity validation | DONE | bounded in 0.0.21 (`9371835`); iterative on `feat/v0.0.22` (`864c4d0`) | Ship in 0.0.22 |
| Security release / WP-SEC2 quadratic and unbounded paths | DONE | F71 (`4316073`) and F76 (`1059c92`) in 0.0.21; F77 (`b9c7865`) and F78 (`4c3788b`) on `feat/v0.0.22` | Ship in 0.0.22 |
| Security release / WP-SEC3 iterative serialiser | DONE | F73 in 0.0.21 (`9ebbb8a`); F74 on `feat/v0.0.22` (`ff44621`) | Ship in 0.0.22 |
| Security release / WP-SEC4 bounded XPath by default | DONE (breaking) | `feat/v0.0.22` (`51d7401`) | Ship in 0.0.22 |
| Security release / WP-SEC5 fuzzing that finds this class | DONE | `dtd_grammar` target and parse round trip on `feat/v0.0.22` (`1025819`) | Ship in 0.0.22 |
| Security release / WP-SEC6 disclosure, then proofs | PARTIAL | GHSA-ccjf-58vf-f66c published; CVE requested; rustsec/advisory-db#3732 open | CVE ID, RUSTSEC merge, Kani proofs (M15), `SECURITY.md` support period |
| M11 (0.0.21 satellites, 0.0.22 oxml and site) | PARTIAL | oxml's WP-SC2 and WP-G2 on `feat/v0.0.22` (`a5063c4`); six satellite release PRs open with the M11 files | Merge the six satellite PRs; the family 0.0.22 |
| M12 to M17 | OPEN | Section 10 | All |

**Next:** merge the satellite 0.0.21 release PRs in order (oxml-json,
xmlschema, oxml-wasm, then oxml-lsp, oxml-cli, oxml-mcp), then release
the family at 0.0.22, then start WP-PERF1.

### Earlier status

- 2026-12-08 (before the release): plan v5 audit at `923fe01` (the 0.0.21 branch merged, not released): 22 new findings, F69 to F90, two of them CRITICAL denials of service (F69, F70) reproduced on default `Limits`; C10 re-scored 9 to 4 and C11 6 to 4; fixes prepared in a private advisory fork.
- 2026-12-05 (after the 0.0.20 release): plan v4; 0.0.20 (M10) released on all 8 members with signed tags; zero open alerts, issues and PRs and green CI on every `main`; Scorecard 8.2 to 8.3; WP-SC1 left only the owner's token revocation.
- 2026-12-05 (morning): plan v3, owner's decisions recorded; 0.0.20 release PRs for oxml and oxml-json merged, satellites pending.
- 2026-12-04: plan v2 at oxml `550e7c9`, v0.0.19: 6.4 / 10 over 15 categories; 0.0.20 fuzzing work on local branches; decisions D2 to D7 and D16 to D22 open.
- 2026-11-29: plan v1 (claude.ai artifact) at oxml `1f850d9`, v0.0.13: 6.1 / 10 over 13 categories; Security workflow red since 2026-11-12 on RUSTSEC-2026-0486, oxml-mcp advisories, family out of lockstep (0.0.13 to 0.0.16).
- 2026-10-06: deep-dive audit at `70de300` (0.0.10 development), 17 critical or high defects reproduced; `doc/ROADMAP.md` set six milestones, 1, 3 and 5 shipped in 0.0.10.
- 2026-10-05: oxmllib.com plan scored the site 6.5 / 10 on its own rubric; trust (3) and accuracy (4) lowest.
- 2026-09 (undated): ergonomics premise check against 0.0.8 found three of five draft phases already shipped.
- 2026-08-28: suite audit of six repositories; 0.0.7 shipped seven of eight candidates.
- 2026-08-23: `doc/HANDOVER.md`; all six crates at 0.0.3, PR #1 open with CI partly red.

## 2. Decisions

IDs D1 to D15 keep plan v1's numbering. Decisions first recorded in
this version start at D16; the draft of this version that preceded the
merge numbered them D1 to D15, and section 15 records the mapping.

### Open

| ID | Decision | Options | Recommendation | Blocks |
| --- | --- | --- | --- | --- |
| D30 | C14N, raised by plan v5 (2026-12-08): xmloxide and xml-sec ship it, and e-invoicing (Peppol, XAdES) and ISO 20022 signing need exclusive C14N | A: keep C14N deferred (D2, D22). B: build C14N 1.0 and exclusive C14N in `oxml` under D3 option A | B, after WP-A1. D2 (no paid tier) is unaffected | WP-C1 |

Plan v5 also left open which XPath entry points become bounded by
default (WP-SEC4). `feat/v0.0.22` settles it: the fallible entry
points are bounded by default, with `EvalContext::unbounded`,
`xpath_one_with` and `xpath_all_with` as the opt-outs (WP-SEC4).

### Made

| ID | Decision | Date | Effect on the plan |
| --- | --- | --- | --- |
| D1 | Restore lockstep, then keep it: all 8 members always share one version and pin siblings at `=N` | 2026-12-02 | v1 WP-H3 DONE at 0.0.17; every milestone ships in all 8 members |
| D8 | Mutation lives in the core crate, not an extension crate | 2026-09 (ergonomics plan) | v1 M3 shipped in core |
| D9 | serde support, if built, is a separate crate (`oxml-serde`) | 2026-09 (ergonomics plan) | WP-E2 stays outside the core |
| D10 | No `ns_map!` macro: `compile_with_namespaces` already takes `&[(&str, &str)]` | 2026-09 (ergonomics plan) | WP-E3 DROPPED |
| D11 | `*:local` is a labelled extension, not XPath 1.0 | 2026-09 (ergonomics plan) | shipped; `xpath/ast.rs` documents it |
| D12 | XSLT and XPath 3.1 are not planned (`xee` exists) | 2026-10-06 (audit) | Section 13 |
| D13 | `fastxml` is not the bar; quick-xml, roxmltree, xee and libxml2 bindings are | 2026-09 (ergonomics plan) | Section 9 |
| D14 | Pretty-printing is opt-in; default output writes no whitespace | 2026-09 (ergonomics plan) | shipped as `SerialiseOptions { indent: None, .. }` |
| D15 | `xpath_one::<f64>` treats NaN as a failure | 2026-09 (ergonomics plan) | shipped in `xpath/typed.rs` |
| D23 | Approved CI tooling: markdownlint-cli2 and the latest `ssg` for the rendered manual; the Secretive ECDSA key may sign tags; Scorecard results are published | 2026-12-02 | Markdown lint exists (WP-G3 makes it required); the manual is oxmllib.com |
| D24 | passmcp gates oxml-mcp's MCP 2026-07-28 conformance in CI | 2026-12-02 | No work item; recorded in oxml-mcp ADR 0002 |
| D25 | No personal email: GitHub noreply for authorship, GitHub private vulnerability reporting for security and conduct reports | 2026-12-03 | Done in 0.0.19; private vulnerability reporting enabled on all 8 (`gh api .../private-vulnerability-reporting`, VERIFIED 2026-12-04) |
| D26 | Scorecard 9 or more (C7.L3) is unreachable for a solo maintainer (Code-Review, Contributors) and is an accepted ceiling | 2026-12-03 | Section 8; C7 cannot reach 10 |
| D27 | `SCORECARD_TOKEN`: a fine-grained PAT, Administration read-only, expiring 2027-03-03 | 2026-12-03 | Risk in section 12; renewal before 2027-03-03 |
| D28 | Branch protection on all 8 mains: 1 approval, last-push approval, signed commits, strict checks, admin bypass | 2026-12-03 | Section 8 (the `BranchProtectionID` alerts); release PRs merge with `--admin` |
| D2 | Commercial model: none. The family is a pure open-source library (option D); no paid tier, no gated feature | 2026-12-05 | Section 4; WP-C1 DEFERRED; work is justified by adoption and proof |
| D3 | C14N, if built, in oxml; cryptography through `xml-sec` (option A) | 2026-12-05 | WP-C1, when a user asks for it |
| D4 | `oxml-serde` deferred until a user asks (option B) | 2026-12-05 | WP-E2 DEFERRED |
| D5 | Keep the current site theme; spend the effort on proof pages (option B) | 2026-12-05 | WP-W3 under option B |
| D6 | Site analytics only if cookieless and self-hosted, otherwise none | 2026-12-05 | WP-W1; P8 stays excluded until a source exists |
| D7 | British English (option A), matching `SerialiseOptions` | 2026-12-05 | WP-D2 |
| D16 | Rename `doc/` to `docs/` in all 8 members in one release (option A) | 2026-12-05 | WP-D2 OPEN; release notes list the moved paths |
| D17 | Pre-built binaries: oxml-cli first, then oxml-lsp and oxml-mcp, for Linux gnu and musl (x86_64, aarch64), macOS (both) and Windows (option A) | 2026-12-05 | WP-I2 OPEN |
| D18 | Packaging: a Homebrew tap and npm for oxml-wasm first, deb and rpm after; each new registry account is the owner's | 2026-12-05 | WP-K1 OPEN |
| D19 | Immutable releases after the workflow drafts, audits and then publishes (option B) | 2026-12-05 | WP-SC7 |
| D20 | Publish ratios only; drop the absolute throughput claim (option C) | 2026-12-05 | WP-B1 OPEN as a documentation change |
| D21 | `cargo-vet` approved as a CI tool for oxml-mcp, oxml and xmlschema (option A) | 2026-12-05 | WP-SC4 OPEN |
| D22 | First differentiator: the XPath function registry; C14N stays deferred under D2 | 2026-12-05 | WP-C2 first in M16 |
| D29 | The `BranchProtectionID` Scorecard alerts are dismissed as "won't fix", citing D26 and D28; only the owner dismisses | 2026-12-05 | Owner action in six repositories; section 8 |

## 3. Summary

- **What:** a pure-Rust XML stack (parser, tree, streaming reader and
  XPath 1.0 in `oxml`; XSD validation in `xmlschema`) with no `unsafe`,
  no network or file access in the parser, and `no_std` support, shipped
  with a CLI, an LSP server, an MCP server, WebAssembly bindings and a
  website as one versioned family.
- **Where it stands:** 5.9 against a target of 10 (6.4 before the plan
  v5 audit), held back most by packaging and distribution (C5, 3),
  security hardening and performance (C10 and C11, 4 each), and build
  and install UX and community files (C3 and C8, 5 each). oxml 0.0.21
  fixed the two CRITICAL denials of service (F69, F70).
- **What changes:** every recursive and expanding path charged to
  `Limits` and bounded by default (WP-SEC1 to WP-SEC6), one input-frame
  tokeniser for tree and stream (WP-A1), an error model before 0.1
  (WP-A2), a single-pass scalar fast path (WP-PERF1), pre-built binaries
  with generated manpages and completions for oxml-cli (WP-I1, WP-I2),
  packaging channels (WP-K1), the community and supply-chain files the
  L3 declaration needs (WP-G2, WP-SC2, WP-SC3), and the site's remaining
  credibility fixes and its move to Cloudflare Workers (WP-W0, WP-W7).
- **Why now:** the 2026 advisory pattern in XML parsers is unbounded
  recursion and quadratic paths, and oxml had both (F69 to F71); the EU
  Cyber Resilience Act applies in full from 2027-12-11; the
  `SCORECARD_TOKEN` expires 2027-03-03.
- **Cost:** eight milestones over 0.0.20 to 0.0.28, plus the oxml 0.0.21
  security release (INFERRED: one milestone per release, effort per work
  package in section 10).

## 4. Commercial lens

| Pillar | Answer |
| --- | --- |
| What | XML parsing, XPath 1.0 and XSD validation in safe Rust, with XXE impossible by construction (no file or socket code in the parser, `doc/ROADMAP.md` scorecard, READ), and the same engine reachable from a shell, an editor, a browser and an LLM agent. There is no paid tier (D2 option D, 2026-12-05). |
| Why us | The W3C XML and XSD conformance ratchets gated in CI, eight fuzz targets required on every oxml pull request (a ninth, `dtd_grammar`, on `feat/v0.0.22`), and the maintainer's ISO 20022 work in the pain001 family (AGENTS.md section 3, READ), a natural first consumer. The asymmetric claim plan v5 aims at: a proved resource-bound contract (`no_std`, `forbid(unsafe_code)`, one `Limits` type charged by every recursion, expansion and allocation path), which no rival makes. |
| Why now | MCP's 2026-07-28 specification is new and oxml-mcp is gated against it by passmcp (D24); oxml-mcp holds a Glama listing graded A on 2026-12-03 (CLAIMED, owner's notes). Plan v5 (2026-12-08): the EU Cyber Resilience Act's reporting duties apply since 2026-09-11 and in full from 2027-12-11; 2026 advisories in quick-xml (RUSTSEC-2026-0194, -0195), xmloxide (RUSTSEC-2026-0599) and libxml2 were unbounded recursion and quadratic paths; e-invoicing: Belgian B2B Peppol from 2026-01-01, French large and mid-size from 2026-09-01 and SMEs from 2027-09-01, German issuing from 2027-01-01; ISO 20022 CBPR+ coexistence ended 2025-11-22; libxml2's maintainer stepped down in 2025-09 and two new maintainers were named 2025-12-09. |
| Why this investment | Adoption and trust, not revenue (D2 option D). Work earns its place by making an existing claim checkable or by making the tools installable without a Rust toolchain; C14N and signatures wait for a user who asks. |
| Expected returns | None monetary (D2 option D). The measure is adoption: crates.io downloads and reverse dependencies outside the maintainer's own crates (0 on 2026-12-04, section 1). |

**Not in scope commercially:** telemetry in any member, network fetching
in the parser, licence changes to the existing MIT and Apache-2.0
crates, and any feature gated behind a licence that the open crates
already ship.

## 5. Method and evidence

- **Read:** `~/Code/IMPLEMENTATION-PLAN-TEMPLATE.md`,
  `~/Code/REPO-STANDARD.md`, `~/Code/AGENTS.md` (sections 3, 6.1, 7.2,
  11, 13), `~/Code/WEBSITE-STANDARD.md` (redirect and runbook parts);
  plan v1 (claude.ai artifact, all 2,216 lines); oxml `doc/ROADMAP.md`,
  `doc/HANDOVER.md`, `doc/ECOSYSTEM.md`, `doc/BENCHMARKS.md`,
  `doc/CONFORMANCE.md`, `CHANGELOG.md`, `.github/workflows/{ci,release}.yml`,
  `scripts/gate.sh`, `complexity-baseline.tsv`, `crates/oxml/Cargo.toml`,
  `crates/oxml/src/{error.rs,dtd.rs,external.rs,stream/machine.rs,xpath/functions.rs,xpath/typed.rs}`,
  `crates/oxml/tests/parser_hardening.rs`, `fuzz/fuzz_targets/xpath_eval.rs`;
  each satellite's `doc/ROADMAP.md`, `README.md` headings and CI floors;
  oxmllib.github.io `content/*.md`, `_layouts/header.html`, `Makefile`,
  `.github/workflows/pages.yml`; on 2026-12-04.
- **Run:** read-only `gh api` GETs, the Scorecard and crates.io public
  APIs, `curl` against oxmllib.com, and `git log`, `git status`,
  `git grep`, `git tag -v` in each local clone.
- **Plan v5 audit (2026-12-08):** `main` at `923fe01` (the 0.0.21
  branch merged, not yet released) against the 2027 bar, in four
  read-only audit and research passes, with every CRITICAL item
  reproduced by hand on default `Limits`; crates.io figures for the
  alternatives fetched 2026-12-08; research citations checked (section
  15). Findings marked VERIFIED from that audit were reproduced by an
  audit probe.

| Command | Result | Date |
| --- | --- | --- |
| `gh api repos/sebastienrousseau/<repo>/dependabot/alerts?state=open --jq length` (8 repos) | 0 each | 2026-12-04 |
| `gh api .../code-scanning/alerts?state=open` (8 repos) | oxml-mcp `BranchProtectionID`; others empty | 2026-12-04 |
| `gh api .../branches/main/protection` (8 repos) | 34, 18, 19, 18, 18, 19, 20 and 4 required checks; `enforce_admins` false; 1 approval; signatures required | 2026-12-04 |
| `gh secret list -R sebastienrousseau/<repo>` (8 repos) | `CARGO_REGISTRY_TOKEN` and `SCORECARD_TOKEN` in all 7 crates; none in the site | 2026-12-04 |
| `gh api .../immutable-releases --jq .enabled` (8 repos) | `false` each | 2026-12-04 |
| `curl https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/<repo>` | 8.2 to 8.3 for 7 crates; HTTP 404 for the site | 2026-12-04 |
| `curl https://crates.io/api/v1/crates/<name>` (7 crates, 8 alternatives) | figures in sections 1 and 9 | 2026-12-04 |
| `git -C <repo> log --oneline origin/main..` | signed commits on local `feat/v0.0.20` in all 7 crates and the site | 2026-12-04 |
| `git tag -v v0.0.19` (oxml) | Good signature, ECDSA `SHA256:YW6A305m...` | 2026-12-04 |
| `curl -sI --max-redirs 0 http://www.oxmllib.com/x/?q=1` | 301 to `https://www.oxmllib.com/x/?q=1`, then 301 to the apex | 2026-12-04 |
| `curl https://oxmllib.com/{index.md,llms.txt,llms-full.txt,sitemap.xml,fr/,accessibility/}` | 404 for `/index.md`; 200 for the rest | 2026-12-04 |
| `curl -H 'Accept-Encoding: gzip' https://oxmllib.com/` and its CSS and JS | 19,748 bytes compressed in all (HTML 6,536; JS 3,240) | 2026-12-04 |
| `git grep -i -E 'rigorous\|battle-tested\|2\.5x\|std::error\.Error' feat/v0.0.20 -- content` (site) | `conformance.md:70`, `schema.md:70` only | 2026-12-04 |
| `grep -n "Io(" crates/oxml/src/error.rs`; `grep -rn "fn graft\|fn code("` | `Io(alloc::string::String)` at line 102; no `graft`, no `code()` | 2026-12-04 |
| Hygiene on oxml `main` (`923fe01`): alerts, issues, PRs, workflows, `cargo audit`, `cargo fmt --check` | 0 alerts, 0 issues and PRs, every workflow green, both tools clean | 2026-12-08 |
| F69 probe: ATTLIST-default doubling chain at 16, 18, 20 and 22 levels (`923fe01`) | 3, 14, 59 and 243 ms | 2026-12-08 |
| F70 probe: linear chain of 80,000 entities, 2.1 MB (`923fe01`) | `fatal runtime error: stack overflow, aborting` | 2026-12-08 |
| `wc -l` on `crates/oxml/src` | `parser.rs` 3,004, `dtd.rs` 1,959, `tree.rs` 1,219 and eight more files over 500 lines | 2026-12-08 |
| `bash scripts/gate.sh` on `feat/v0.0.22` | all green; 682 tests and 35 doctests | 2026-12-08 |

- **Not done:** no build, test, coverage, fuzz, benchmark, complexity or
  Lighthouse run (the machine has 8 GB and little free memory); test
  counts, coverage figures and benchmark ratios come from CI floors and
  documents. Site Core Web Vitals, a manual accessibility pass, docs.rs
  build status, Glama grades and the OpenSSF Best Practices gold
  percentage were not measured. Plan v1's external market and timing
  facts were not re-checked. The site's accessibility figure comes from
  a local build's `public/accessibility-report.json` dated 2026-12-03,
  not from CI.
- **Provenance:** each finding carries VERIFIED, READ, CLAIMED or INFERRED.

## 6. Findings

F1 to F52 keep plan v1's numbering, so its history stays traceable;
findings first raised in plan v2 start at F53, and those of the plan v5
audit (2026-12-08, at `923fe01`, default `Limits` unless stated) at
F69. Plan v1's own "Fixed by" for a closed finding is kept; open ones
point to the work package that now owns them.

### Closed since plan v1 or before it

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed by |
| --- | --- | --- | --- | --- | --- | --- |
| F1, F2, F12, F15 | CRITICAL and HIGH | C10 | XPath, entity-cache, stream and DTD bounds | CHANGELOG `[0.0.10]` and `[0.0.11]` Security | READ | WP-M1 (DONE) |
| F3 to F7 | CRITICAL and HIGH | C9 | XPath 1.0 semantics and axis performance | CHANGELOG `[0.0.10]` | READ | WP-X1 (DONE) |
| F8 to F11 | CRITICAL and HIGH | C9 | Mutation memory, double free, document order, validation | CHANGELOG `[0.0.10]`, `[0.0.11]` | READ | WP-T1 (DONE) |
| F13 | HIGH | C10 | Any `<?xml...` PI was read as the declaration | `tests/parser_hardening.rs:13-23` now tests `<?xml-stylesheet ...?>` | READ (was INFERRED in v1) | WP-M1 (DONE) |
| F14, F16 | HIGH | C9 | Chunked streaming and `!Send` async reader | `fuzz/fuzz_targets/stream_chunked.rs`; `tests/async_stream.rs` | READ | WP-S1 (DONE) |
| F17 | HIGH | C2 | Security docs contradicted the code | CHANGELOG `[0.0.10]` "Documentation corrected" | READ | WP-D1 (DONE) |
| F18 | HIGH | C7 | RUSTSEC-2026-0486 (rustix) in the core | CHANGELOG `[0.0.17]` Security; 0 alerts 2026-12-04 | VERIFIED | WP-H1 (DONE) |
| F19 | HIGH | C7 | oxml-mcp `rmcp` RUSTSEC-2026-0462 and unmaintained `chrono` | oxml-mcp `Cargo.lock`: `rmcp` 3.12.0, no `chrono`; 0 alerts | VERIFIED | WP-H2 (DONE) |
| F20 | HIGH | C10 | oxml-mcp CodeQL `rust/unsafe-deserialization` (#20) | no open CodeQL alert in oxml-mcp, 2026-12-04 | VERIFIED | WP-H2 (DONE) |
| F21 | MEDIUM | C7 | oxml-mcp `cargo deny` could not find its toolchain | oxml-mcp CI and Security green on `main`, 2026-12-04 | VERIFIED | WP-H2 (DONE) |
| F22 | MEDIUM | C1 | Lockstep broken (0.0.13 to 0.0.16) | all 8 at 0.0.19 | VERIFIED | WP-H3 (DONE) |
| F38 | MEDIUM | C7 | Scorecard Vulnerabilities alerts in oxml and oxml-mcp | 0 such alerts, 2026-12-04 | VERIFIED | WP-H1, WP-H2 (DONE) |
| F41 | HIGH | P5 | `std::error.Error` in `content/migrate-lxml.md` | `git grep` finds none on site `feat/v0.0.20` | VERIFIED | WP-W0 (DONE for this item) |
| F52 | LOW | C2 | Premise errors in the ergonomics draft (axes, functions, entity protection existed) | plan v1 M7 table | READ | WRONG-PREMISE, no work |
| F69 | CRITICAL | C10 | Entity references in an ATTLIST default were followed by `check_att_value` with no memo and no budget: a doubling chain cost 4x per two levels (653 bytes at 22 levels took 243 ms; 40 levels would take hours, extrapolated); affected `parse` and the stream, oxml 0.0.4 to 0.0.20 | `dtd.rs:1621-1692`, called at `:1216`; probe at 16, 18, 20, 22 levels: 3, 14, 59, 243 ms (`923fe01`) | VERIFIED | WP-SEC1 (DONE in 0.0.21, `9371835`; GHSA-ccjf-58vf-f66c) |
| F70 | CRITICAL | C10 | The same recursion had no depth bound: a linear chain of 80,000 entities (2.1 MB, under the 16 MB `max_dtd_bytes` default) aborted the process with a stack overflow; Tokio's 2 MB worker stacks lower the threshold; `visiting.contains` was O(n^2) | `dtd.rs:1686`; `fatal runtime error: stack overflow, aborting` (`923fe01`) | VERIFIED | WP-SEC1 (DONE in 0.0.21, `9371835`; GHSA-ccjf-58vf-f66c) |
| F71 | HIGH | C10 | `next_reference` ran `find("<![CDATA[")` over the rest of the text for every `&`, so `expand_text` was quadratic: 400 KB took 16.2 s | `parser.rs:594-613`, `:2548`; after the fix, 8 references to a 400 KB entity: 12.9 s before, 43 ms after | VERIFIED | WP-SEC2 (DONE in 0.0.21, `4316073`; GHSA-ccjf-58vf-f66c) |
| F73 | HIGH | C10 | The serialiser recursed per level and the mutation API has no depth cap: a 200,000-deep tree built with `append_element` overflowed the stack in `to_xml()` | `serialise.rs:265-399`, `tree/mutate.rs:143`; after the fix the same chain serialises in 0.4 s, output byte-for-byte unchanged | VERIFIED | WP-SEC3 (DONE in 0.0.21, `9ebbb8a`; GHSA-ccjf-58vf-f66c) |
| F76 | MEDIUM | C10 | The streaming duplicate-attribute check was O(n^2), the RUSTSEC-2026-0194 shape the tree parser already fixed (4,000 attributes: stream 433 ms, tree 47 ms) | `stream/scan.rs:587-596`; after the fix, 4,000 attributes: 451 ms before, 71 ms after | VERIFIED | WP-SEC2 (DONE in 0.0.21, `1059c92`) |

### Open

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed by |
| --- | --- | --- | --- | --- | --- | --- |
| F23 | MEDIUM | C9 | No differential XPath harness against libxml2 or sxd-xpath; the v1 M2 gate was never built | `grep -ri differential` in oxml finds none, 2026-12-04 | VERIFIED | WP-X2 |
| F24 | MEDIUM | C9 | XPath fuzzing draws expressions from a fixed list | `fuzz/fuzz_targets/xpath_eval.rs:26` `const EXPRS` | READ (was CLAIMED in v1) | WP-X2 |
| F25 | MEDIUM | C6 | `ErrorKind::Io(String)` drops the source chain; no stable error codes for CLI and LSP | `crates/oxml/src/error.rs:102`; no `fn code(` | READ | WP-A2 (absorbs WP-X3) |
| F26 | MEDIUM | C11 | `tracing` is 8 spans with few fields; no overhead benchmark | span count 3 + 2 + 1 + 1 + 1 across `xpath/mod.rs`, `stream/reader.rs`, `stream/async_reader.rs`, `serialise.rs`, `parser.rs` | READ (count), CLAIMED (rest) | WP-S2 |
| F27 | LOW | C9 | No `futures-io` adapter for the sans-I/O `Core` | `crates/oxml/Cargo.toml:35-47` features: std, libm, xpath, async, tracing | READ | WP-S2 |
| F28 | MEDIUM | C9 | ATTLIST defaults are parsed and discarded (XML 1.0 section 5.1) | `crates/oxml/src/dtd.rs:192` "used for nothing yet"; `:1076` `let _ = self.parse_default_decl(dtd)?` | READ (was CLAIMED in v1) | WP-P1, on WP-A1's input frames |
| F29 | MEDIUM | C11 | `ExternalSource::fetch` is called per reference with no per-parse cache | call sites `parser.rs:859`, `parser.rs:2417`, `dtd.rs:1361`; no cache in `external.rs` | READ (call sites), INFERRED (no cache elsewhere) | WP-P1 |
| F30 | MEDIUM | C9 | Error offsets on CRLF and decoded input refer to normalised text | audit `parser.rs:190-203` (2026-10-06); reproduced as F81 (2026-12-08) | VERIFIED (was CLAIMED) | WP-A2 |
| F31 | LOW | C11 | `Document::xpath_one` recompiles on every call; `translate()` is no longer O(len x from) (`BTreeMap`, `xpath/functions.rs:381`) | `xpath/typed.rs:187`, no cache | READ | WP-A2 (absorbs WP-X3) |
| F32 | MEDIUM | C11 | Ratios measured, no absolute MB/s ever recorded | `doc/BENCHMARKS.md:6,25` | READ | WP-B1 |
| F33 | LOW | C2 | `doc/HANDOVER.md` describes the 2026-08-23 branches; `doc/ROADMAP.md` now carries the superseded banner | `doc/HANDOVER.md:3` | READ | WP-D2 |
| F34 | LOW | C6 | Two near-duplicate test files, `attribute_normalisation.rs` and `attribute_normalization.rs` | `crates/oxml/tests/` | VERIFIED | WP-D2 |
| F35 | MEDIUM | C3 | oxml-cli has no `GNUmakefile` install contract, no generated manpage or completions, and no staged-install smoke test (narrowed in v2; binaries and packaging moved to F61 and F62) | file listing; `Cargo.toml` has no generator | VERIFIED | WP-I1 |
| F36 | MEDIUM | C8 | `AGENTS.md` exists only in oxml-mcp (oxml declares L3 and `core` in `.compliance.yml`); `SUPPORT.md`, root `DEVELOPMENT.md`, `.editorconfig`, a pre-commit config and `.devcontainer/` are absent in all 8; `CITATION.cff` only in oxml | file listing, 2026-12-04; oxml's files on `feat/v0.0.22` (`a5063c4`), the satellites' in their 0.0.21 release PRs (2026-12-08) | VERIFIED | WP-G2 (PARTIAL) |
| F37 | LOW | C7 | No `KEYS.asc` (keys only in `.github/allowed_signers`), no REUSE metadata or lint; Scorecard License 9 in six crates where oxml-mcp's `LICENSES/` scores 10 | file listing; Scorecard API 2026-12-03; oxml's files on `feat/v0.0.22` (`a5063c4`), the satellites' in their 0.0.21 release PRs (2026-12-08) | VERIFIED | WP-SC2 (PARTIAL) |
| F39 | MEDIUM | C6 | Committed complexity baselines: xmlschema 40, oxml 20 (22 at plan v4), oxml-json 2, oxml-cli, oxml-lsp and oxml-mcp 1 each, oxml-wasm 0 | `tail -n +2 complexity-baseline.tsv \| grep -c .` (oxml on `feat/v0.0.22`, 2026-12-08) | VERIFIED | WP-Q1 |
| F40 | MEDIUM | C2 | Docs root is `doc/` in all 8 members; REPO-STANDARD requires `docs/` | file listing | VERIFIED | WP-D2 |
| F42 | MEDIUM | P5 | "Rigorously" and "Rigorous" remain (`content/conformance.md:70`, `content/schema.md:70`); "Battle-tested" is gone | `git grep` on site `feat/v0.0.20` | VERIFIED | WP-W0 |
| F43 | MEDIUM | P5 | The homepage proof strip keeps "O(1)" without the shapes it holds for (`content/index.md:166`, also `:95`, `:115`); "2.5x" is gone | `grep -n 'O(1)' content/index.md` | VERIFIED | WP-W0 |
| F44 | MEDIUM | P5 | Only `examples/hero.rs` and `tree.rs` are compiled, with `cargo check`; 13 Rust blocks in content pages are not | `Makefile:30-31`; `grep -c '```rust' content/*.md` (4, 3, 4, 1, 1) | VERIFIED | WP-W0 |
| F45 | LOW | P4 | The language switch links `?lang=en` and `fr/?lang=fr` | site `_layouts/header.html:37-38` on `feat/v0.0.20` | VERIFIED | WP-W1 |
| F46 | LOW | P4 | The homepage `<title>` puts an em dash between "oxml" and "Memory-Safe XML Toolkit for Rust and WebAssembly"; the `SoftwareSourceCode` JSON-LD half of v1's finding is fixed | live `<title>` and JSON-LD types on `/` | VERIFIED | WP-W1 |
| F47 | MEDIUM | P6 | No axe, Pa11y or Lighthouse CI; the Website workflow runs `make build` and `make check`; `ssg`'s own scan reports 0 issues over 38 pages in a local build | `.github/workflows/pages.yml`; `public/accessibility-report.json` (2026-12-03) | VERIFIED | WP-W1 |
| F48 | MEDIUM | P5 | Benchmarks, conformance and security pages are hand-written, not generated from CI artefacts | `content/benchmarks.md`, `content/conformance.md`; only `scripts/generate_llms.py` exists | INFERRED | WP-W2 |
| F49 | LOW | P4 | `/llms.txt` and `/llms-full.txt` exist, per-page Markdown (`/index.md`) returns 404 | `curl`, 2026-12-04 | VERIFIED | WP-W2 |
| F50 | LOW | C8 | The site has no `SECURITY.md` and no published Scorecard (API 404) | file listing; Scorecard API | VERIFIED | WP-W6 (moved from v1 WP-W1) |
| F51 | MEDIUM | C9 | No `graft`: a subtree cannot move between documents with namespace re-prefixing | no `fn graft` in `crates/oxml/src` | VERIFIED | WP-E1 |
| F53 | MEDIUM | C7 | A long-lived `CARGO_REGISTRY_TOKEN` secret is stored in all 7 crate repositories, no workflow reads it, and `release.yml` states that none is stored | `gh secret list` (oxml secret updated 2026-10-04); `.github/workflows/release.yml:13-14`; `grep secrets.CARGO_REGISTRY_TOKEN` finds nothing | VERIFIED | WP-SC1 |
| F54 | MEDIUM | C2 | Six satellites kept their own `doc/ROADMAP.md`, a second plan for the same family (AGENTS.md 13.1), with no superseded banner | `find -iname '*roadmap*'` in each member | VERIFIED | WP-P2 |
| F55 | LOW | C7 | Scorecard Branch-Protection ends in an internal error (-1) on oxml, oxml-json, oxml-wasm, oxml-cli and oxml-lsp; the cause is likely that the 2026-12-03 run predates the `SCORECARD_TOKEN` set at 15:52Z that day | Scorecard API, 2026-12-03; `gh api .../actions/secrets` | VERIFIED (score), INFERRED (cause) | WP-SC5 |
| F56 | MEDIUM | C4 | Scorecard Signed-Releases is 2: one of the last five releases carries provenance, and no release is immutable | Scorecard API detail for oxml, 2026-12-03; `immutable-releases` `false` on all 8 | VERIFIED | WP-SC7 |
| F57 | LOW | C7 | No dependency provenance policy (`cargo-vet`, `supply-chain/`) in any member | `ls supply-chain` | VERIFIED | WP-SC4 |
| F58 | MEDIUM | C7 | No member keeps the committed, CI-enforced dependency baseline AGENTS.md 11.4 requires | registry packages in `Cargo.lock`: oxml-mcp 117, oxml 101, xmlschema 53, oxml-wasm 47, oxml-cli 2, oxml-lsp 2, oxml-json 0; no baseline file or gate step | VERIFIED | WP-SC3 |
| F59 | LOW | C1 | The `Markdown lint` job runs in every crate but is required on no `main`; no CI check enforces README heading order or rejects unresolved template tokens (AGENTS.md 7.3) | `gh api .../branches/main/protection`; `grep` of `scripts/` | VERIFIED (lint), READ (README) | WP-G3 |
| F60 | LOW | C2 | oxml-mcp has no `ARCHITECTURE.md` (it has `PROTOCOL.md` and `TOOL-DESIGN.md`) | `ls doc` | VERIFIED | WP-D2 |
| F61 | MEDIUM | C4 | No pre-built binaries: each 0.0.19 crate release carries five assets (`.crate`, CycloneDX SBOM, `.sha256`, `.sigstore.json`, `.intoto.jsonl`); `release.yml` has no `workflow_dispatch` dry run | `gh release view v0.0.19 -R sebastienrousseau/oxml-cli --json assets`; `grep workflow_dispatch` | VERIFIED | WP-I2 |
| F62 | MEDIUM | C5 | No packaging beyond crates.io: no `pkg/` formats, no distro, Homebrew or Nix package, oxml-wasm absent from npm, oxml-mcp's digest-pinned `Dockerfile` built only by Glama | file listing; `https://registry.npmjs.org/oxml-wasm` "Not found" | VERIFIED | WP-K1 |
| F63 | MEDIUM | C9 | xmlschema passes 96.1% of decided XSD tests; `xs:redefine` and substitution groups are not enforced | xmlschema `README.md:165`, `doc/ROADMAP.md`, `src/support.rs:197` | READ | WP-X12 |
| F64 | LOW | C9 | 28 W3C XML tests reach no decision: 14 need namespace processing off, 8 Namespaces 1.1, 6 other encodings | `doc/CONFORMANCE.md:94,203` | READ | WP-X13 |
| F65 | LOW | C7 | oxml-json's OpenSSF Best Practices badge is Passing (Scorecard 5); the other six crates are Silver (7) | Scorecard API CII-Best-Practices, 2026-12-03 | VERIFIED | WP-SC6 |
| F66 | LOW | C8 | The site has no `CONTRIBUTING.md` and no `docs/WEBSITE-RUNBOOK.md`; `http://www` reaches the apex in two hops where WEBSITE-STANDARD wants one | file listing; `curl -sI --max-redirs 0` | VERIFIED | WP-W6 |
| F67 | MEDIUM | C10 | ClusterFuzzLite (AGENTS.md 6.1) runs on no member's `main` yet | `.clusterfuzzlite/` committed only on unpushed local branches | VERIFIED | WP-F1 |
| F68 | LOW | C2 | The 0.0.10 CHANGELOG ("replaces the stored registry token") reads as done while F53 holds | `CHANGELOG.md:383` | READ | WP-SC1 |
| F72 | HIGH | C9 | Entity replacement text is validated as markup, then inserted as characters: `<!ENTITY e "<b>x</b>">` gives a text node, not an element; `doc/CONFORMANCE.md:73` and `doc/ROADMAP.md:69` say it is "included as markup" | `parser.rs:1508-1512`, `:2530-2613` | VERIFIED | WP-A1 |
| F74 | MEDIUM | C10 | `try_to_xml` returns `Ok` for a tree deeper than `MAX_DEPTH` (256) that cannot be parsed back; the round-trip promise at `serialise.rs:53-56` fails | audit probe (`923fe01`); fixed on `feat/v0.0.22` (`ff44621`): `try_to_xml` refuses trees deeper than `max_depth` | VERIFIED | WP-SEC3 (DONE on `feat/v0.0.22`, ships in 0.0.22) |
| F75 | HIGH | C10 | `evaluate`, `xpath_one`, `xpath_all` and `EvalContext::new()` carry no evaluation budget: `count(//a[//a[//a]])` on 400 elements takes 2.49 s; documented as residual risk, but it is the default path | `xpath/mod.rs:226-257`, `context.rs:58-73`; fixed on `feat/v0.0.22` (`51d7401`) for the fallible entry points | VERIFIED | WP-SEC4 (DONE on `feat/v0.0.22`, ships in 0.0.22) |
| F77 | MEDIUM | C10 | The streaming reader's name table and `entity_cache` only grow, so an endless stream of unique names breaks the bounded-memory claim | `scan.rs:28-34,83-104`, `parser.rs:289`; fixed on `feat/v0.0.22` (`b9c7865`): both bounded at 4,096 entries, 200,000 unique names 84 MB before, 1.1 MB after | READ (finding), VERIFIED (fix) | WP-SEC2 (DONE on `feat/v0.0.22`, ships in 0.0.22) |
| F78 | MEDIUM | C9 | The expansion budget is charged once per nesting level plus the validation sub-parse, so correct documents fail early; limit errors inside PE-built declarations are swallowed | `parser.rs:2393,2602-2609`, `dtd.rs:818`; fixed on `feat/v0.0.22` (`4c3788b`) | VERIFIED | WP-SEC2 (DONE on `feat/v0.0.22`, ships in 0.0.22) |
| F79 | MEDIUM | C6 | No fuzz target or property asserts that parse, then `to_xml`, then parse is a fixed point for accepted input; no fuzz target aims at DTD-heavy input or checks time per byte | `fuzz/fuzz_targets/parse.rs:23-40`, `tests/properties.rs`; fixed on `feat/v0.0.22` (`1025819`): `dtd_grammar` target and the round trip in `parse` | READ | WP-SEC5 (DONE on `feat/v0.0.22`, ships in 0.0.22) |
| F80 | MEDIUM | C11 | The tree parser makes 4 to 5 full passes (version, `<` count, line endings char by char, Char check, standalone) and always copies (`into_owned`); `Reader::new` copies too; the stream clones two strings per element and attribute | `parser.rs:384-428,654-711`, `reader.rs:135`, `scan.rs:549-558` | READ | WP-PERF1 |
| F81 | MEDIUM | C9 | Error offsets refer to the line-ending-normalised (and decoded) text: `<r>\r\n\r\n\r\n<a></b></r>` reports 9 where the input byte is 12; confirms F30 | `parser.rs:384-395`, `error.rs:20` | VERIFIED | WP-A2 |
| F82 | MEDIUM | C6 | `Error` has public fields and is not `#[non_exhaustive]`; neither are `Encoding`, `EvalError`, `NodeError`, `NodeKind`, `QueryError`, `Value` or the public XPath AST; `XPathError` is an offset plus free text | `error.rs:17`, `encoding.rs:32`, `xpath/context.rs:117`, `xpath/parser.rs:32`; `QueryError` is `#[non_exhaustive]` on `feat/v0.0.22` (`51d7401`) | READ | WP-A2 |
| F83 | MEDIUM | C6 | `Unterminated(&'static str)` and `MalformedDtd(&'static str)` are free text, and `error_kind` classifies limit hits by comparing strings; `ExternalSource::fetch` returns `Option<&str>`: no error, no owned or lazy content, no base URI, and no `Sync` bound where the readers require one | `error.rs:63,108`, `dtd.rs:254-264`, `external.rs:39-45` | READ | WP-A2 |
| F84 | MEDIUM | C9 | Document order differs before and after mutation: `(/r/@a \| /r/namespace::p)[1]` returns the attribute on a fresh parse and the namespace node after any `set_attribute`; XPath 1.0 section 5 puts namespace nodes first | `tree.rs:1066-1070`, `parser.rs:1220-1227` | VERIFIED | WP-A3 |
| F85 | LOW | C11 | On a dirty document every evaluation re-walks the whole tree; `Seen` allocates an arena-sized `Vec<bool>` per step | `xpath/eval.rs:467-506` | READ | WP-A3 |
| F86 | LOW | C9 | Slot generations wrap at `u32` (stale `NodeId` aliasing after 2^31 reuses of one slot, not reproduced); `compact()` never shrinks `nodes` or `spans`; `element_by_id` can return a dead id | `tree.rs:659,842-844,1109`, `tree/compact.rs:21-36` | READ | WP-A3 |
| F87 | MEDIUM | C9 | Three grammars must agree: the tokeniser, `scan.rs` (mirrors the tree driver "arm for arm", with `collapse`, end tags and the Char check copied) and `probe.rs`; only `stream_chunked` fuzzing guards the agreement | `scan.rs:465-499,618-631`, `probe.rs` | READ | WP-A1 |
| F88 | LOW | C6 | Files over 500 lines: `parser.rs` 3,004, `dtd.rs` 1,959, `tree.rs` 1,219, `scan.rs` 670, `xpath/eval.rs` 655, `machine.rs` 657, `encoding.rs` 602 and four more; `check-complexity.py` has no per-file ceiling | `wc -l`; `scripts/check-complexity.py:35` | VERIFIED | WP-Q1 (file ceiling) |
| F89 | LOW | C6 | No cargo-mutants, no Kani, no `wasm32` build in the core's CI; Miri runs `--lib` only, which adds little under `forbid(unsafe_code)`; a stale `ci.yml:228-235` comment says there is no x86_64 bench baseline, but one exists | `.github/workflows/*`, `benches/comparison.rs:120` | READ | WP-SEC5, WP-SEC6; cargo-mutants and the `wasm32` check are M15 verification items |
| F90 | MEDIUM | C8 | oxmllib.com deploys through GitHub Pages; the owner's standard requires Cloudflare Workers static assets with a workers.dev preview; docs.oxmllib.com (new in 0.0.21) is in no finding or P-category | site `.github/workflows/pages.yml`; oxml `.github/workflows/docs.yml` | READ | WP-W7 |
| F91 | LOW | C8 | GitHub Discussions are disabled on oxml, but the issue chooser linked them; the link now points at `SUPPORT.md` (the owner may enable Discussions instead) | `.github/ISSUE_TEMPLATE/config.yml` on `feat/v0.0.22` | VERIFIED | WP-G2 (DONE for oxml on `feat/v0.0.22`) |

## 7. Scorecard and the 10/10 bar

Scored 2026-12-04 for the family as a whole, with C10 and C11 re-scored
on 2026-12-08 by the plan v5 audit at `923fe01` (before oxml 0.0.21; not
re-scored since): a category scores what its weakest member earns, since the members ship as one version. Plan v1's
product categories map as follows: P1 Correctness is C9, P2 Performance
is C11, P3 Security (library) is C10; P4 to P8 (the site) keep their v1
IDs.

| # | Category | Score | Evidence for the score | Gate that holds it |
| --- | --- | --- | --- | --- |
| C1 | Identity and README | 8 | Template headings in order in every crate (oxml `README.md` lines 31 to 1324), demo GIF from a VHS tape in all 7 crates, MSRV policy in `doc/MSRV-AND-DEPRECATION.md`, lockstep claim true again (F22); loses for F59 | `doc links`, `READMEs match` in `scripts/gate.sh` |
| C2 | Documentation | 7 | Rendered manual at oxmllib.com deployed by Actions (`build_type: workflow`), ADRs in 7 crates, four migration guides, link check in CI; loses for F33, F40, F54, F60 | `Examples cover the public API`, doc link check in `ci.yml:334` |
| C3 | Build and install UX | 5 | `cargo` and a `Makefile` work in all members; no install contract, manpages or completions for the CLI (F35) | none for install |
| C4 | Releases and pre-built binaries | 6 | Signed annotated tags, Keep a Changelog, tag-triggered Trusted Publishing, SBOM, SLSA provenance and checksums on every release; no binaries or dry run (F61), Signed-Releases 2 (F56) | `release.yml` preflight |
| C5 | Packaging and distribution | 3 | crates.io only (F62) | none |
| C6 | Quality gates in CI | 8 | 3-OS test matrix, MSRV 1.89.0, clippy `-D warnings`, line coverage floor 95% and branch floor 80% in all 7 crates, feature powerset, Miri, `no_std` on 3 targets, per-push fuzz jobs, complexity ratchet; semver report only (section 8), F25, F34, F39 | required checks listed in section 5 |
| C7 | Supply chain and security | 7 | `cargo audit` and `cargo deny` required, actions pinned by SHA, private reporting, Scorecard 8.2 to 8.3, Silver badge in six crates; loses for F37, F53, F55, F57, F58, F65; capped below 10 by D26 | `cargo audit`, `cargo deny`, `Scorecard analysis` |
| C8 | Community and governance | 5 | Code of conduct, contributing guide, governance, DCO enforced, issue and PR templates in all 7 crates; F36, F50, F66 | `DCO sign-off` |
| C9 | Correctness and conformance (v1 P1) | 8 | 100% of 2,557 decided W3C XML tests; 96.1% of decided XSD tests; both ratcheted; capped at 8 without the differential harness (F23); F24, F27, F28, F30, F51, F63, F64 | `W3C conformance`, `W3C XSD conformance` |
| C10 | Security hardening (v1 P3) | 4 | `#![forbid(unsafe_code)]` CI-checked, `Limits` with three profiles, no I/O in the parser, eight fuzz targets in oxml and one or two per satellite, `doc/ASSURANCE-CASE.md` and `doc/SECURITY-MODEL.md`; but two CRITICAL denials of service in a published release (F69, F70), unbounded XPath by default (F75) and a serialiser stack overflow (F73); fuzzers are byte-level and never reached F69 to F71; F67 | `Forbid unsafe`, `Fuzz (*)`, `Miri`, `cargo audit` |
| C11 | Performance (v1 P2) | 4 | 0.50 allocations per node held by a test (`tests/allocations.rs`), paired ratios against quick-xml and roxmltree: events at 0.089x quick-xml, tree at 0.319x roxmltree; 4 to 5 pre-passes and a full copy before parsing (F80); quadratic paths (F71, F76, F77); no absolute figure (F32); F26, F29, F31 | `Benchmarks compile and run` |
| P4 | SEO and AI search | 7 | hreflang en, fr and x-default, sitemap, `SoftwareSourceCode` and `SoftwareApplication` JSON-LD, `/llms.txt` and `/llms-full.txt` live (VERIFIED 2026-12-04); loses for F45, F46, F49; no CI gate | none |
| P5 | Site accuracy | 6 | v1's Phase 0 further along: F41 fixed, "Battle-tested" and "2.5x" gone; F42, F43, F44, F48 remain | `make check` (partial) |
| P6 | Site accessibility | 6 | `ssg`'s scan reports 0 issues over 38 pages against WCAG 2.2 (local build, 2026-12-03); `/accessibility/` statement live; no axe or manual pass, not a CI gate (F47) | none |
| P7 | Site performance | 5 | Homepage HTML, CSS and JS 19,748 bytes compressed (budget 100 KB), JS 3,240 bytes (budget 20 KB) (VERIFIED 2026-12-04); LCP, INP and CLS not measured; no Lighthouse CI | none |
| P8 | Conversion | excluded | not measured: no analytics source exists (D6) | none |

Average of the 15 scored categories: (8 + 7 + 5 + 6 + 3 + 8 + 7 + 5 +
8 + 4 + 4 + 7 + 6 + 6 + 5) / 15 = 89 / 15 = 5.9 (6.4 before the plan v5
re-score of C10 and C11).

The plan v5 audit also scored five broader categories, mapped onto this
rubric; a score resting on a claim the code does not hold is capped at
the evidence.

| Category (v5 view) | Score | Primary bottleneck | Key 10/10 unlock |
| --- | --- | --- | --- |
| Architecture and feature completeness (C9 in part) | 6 | Entity text inserted as characters, not markup (F72); two hand-mirrored drivers plus a third grammar (F87); no C14N or extension functions | WP-A1, WP-C2, D30 |
| Performance, concurrency and resources (C11) | 4 | 0.089x quick-xml events, 0.319x roxmltree tree; pre-passes and a full copy (F80); quadratic paths (F71, F76, F77) | WP-PERF1; ratio gate raised each release |
| Security, hardening and supply chain (C7, C10) | 4 | F69, F70 in a published release; F75; F73 | WP-SEC1 to WP-SEC6 |
| Verification, testing and reliability (C6) | 7 | Byte-level fuzzers with no DTD grammar or time oracle; no serialise fixed point (F79); no mutation testing; no XPath differential (F23) | WP-SEC5, WP-X2, weekly cargo-mutants |
| Product, DX and observability (C1 to C5, C8) | 6 | Error offsets wrong on CRLF input (F81); free-text error reasons, no codes, enums not `#[non_exhaustive]` (F82, F83); no binaries or packages; 8 tracing spans | WP-A2; M13 and M14 |

Five-category average: (6 + 4 + 4 + 7 + 6) / 5 = 5.4.

### C1. Identity and README: the 10/10 bar

1. Every member's README follows `~/Code/README-TEMPLATE.md` heading order, checked by a script in each gate.
2. No unresolved `{{TOKEN}}` in any committed README, checked in CI.
3. Install snippets name the current version, checked against `Cargo.toml` (`release inputs` step).
4. The lockstep claim holds at every release (holds since 0.0.17).
5. Install and Quick Start snippets run in CI (L3).

**Gate:** a `README template` step in `scripts/gate.sh` and its CI job, required on `main`.

### C2. Documentation: the 10/10 bar

1. `docs/` is the single documentation root in every member.
2. Root `DEVELOPMENT.md` reproduces every CI gate locally.
3. `ARCHITECTURE.md` in every crate, ADRs for every questioned decision.
4. One plan for the family (this file); every other plan carries the superseded banner; no dated handover older than 30 days.
5. The manual at oxmllib.com is rebuilt on every release with the latest `ssg`.

**Gate:** the doc link check, required; the site's `Build and gate` job.

### C3. Build and install UX: the 10/10 bar

1. `make DESTDIR=/tmp/stage install` installs oxml-cli, its manpage and bash, zsh and fish completions to FHS paths on a clean runner.
2. Manpages and completions are generated from the argument definitions at build time, never committed.
3. The same contract for oxml-lsp and oxml-mcp binaries.

**Gate:** a `staged install` CI job, required.

### C4. Releases and pre-built binaries: the 10/10 bar

1. Binaries for the D17 target matrix on every release, each archive with binary, manpage, completions and licences.
2. Every asset in SHA-256 sums, a Sigstore bundle and SLSA provenance.
3. `workflow_dispatch` dry run of the release workflow before any new release machinery is used.
4. Scorecard Signed-Releases 10.

**Gate:** `release.yml` preflight and dry-run job; Scorecard Signed-Releases tracked in section 1.

### C5. Packaging and distribution: the 10/10 bar

1. `pkg/` holds each channel chosen in D18, generated from the release build.
2. `docs/packaging.md` addressed to packagers: licence, MSRV policy, offline build, signature verification.
3. At least two channels live, verified by installing from them in CI.

**Gate:** a `packaging` CI job that installs each package in a container.

### C6. Quality gates in CI: the 10/10 bar

1. Every job in `ci.yml` is a required check, including `Markdown lint`.
2. ClusterFuzzLite on every pull request and the seed corpus replayed by the gate (AGENTS.md 6.1).
3. Complexity baselines at zero offenders, or shrinking every release.
4. Stable error codes on every error kind, documented and checked (F25).
5. API breakage check blocking from 1.0 (section 8 until then).

**Gate:** branch protection's required check list; `Complexity ratchet`.

### C7. Supply chain and security: the 10/10 bar

1. No stored long-lived publishing credential in any repository.
2. A committed dependency baseline per lockfile that only shrinks, with an inventory giving each dependency's reason.
3. Dependency provenance policy (D21).
4. `KEYS.asc` and a verification guide; REUSE lint green.
5. Silver badge on all 7 crates; Scorecard 9 or more (not reachable solo, D26).

**Gate:** `cargo deny`, `cargo audit`, a `dependency baseline` step, `Scorecard analysis`.

### C8. Community and governance: the 10/10 bar

1. `AGENTS.md`, `SUPPORT.md`, `CITATION.cff`, `.editorconfig` and a pre-commit config in every member.
2. `.devcontainer/` boots to a working `make` in every crate.
3. A CI-checked table of which member has which file, so the layout cannot drift.
4. The site carries `SECURITY.md`, `CONTRIBUTING.md` and its runbook.

**Gate:** a `family layout` check in each gate.

### C9. Correctness and conformance: the 10/10 bar

1. W3C XML: 100% of decided, with the 28 undecided tests either supported or excluded by a documented feature boundary.
2. W3C XSD: 100% of decided, `xs:redefine` and substitution groups enforced.
3. XPath: a differential harness against libxml2 or sxd-xpath over generated expressions, zero unexplained differences.
4. Every audit probe from 2026-10-06 is a unit test; ATTLIST defaults applied.

**Gate:** `W3C conformance`, `W3C XSD conformance`, an `XPath differential` job.

### C10. Security hardening: the 10/10 bar

1. ClusterFuzzLite in `code-change` mode on every pull request in every crate.
2. Every input that once found a bug committed and replayed by `make check`.
3. `Limits::strict()` rejects every audit probe (`tests/security_budgets.rs`).
4. Every scheduled Security workflow green every day.
5. Every recursive or expanding path charged to one `Limits` field and bounded by default on every entry point; a generated table in `doc/SECURITY-MODEL.md` names each path, its `Limits` field and the test, fuzz target or proof that holds it (plan v5).
6. A DTD-grammar fuzz target with a time-per-input-byte ceiling, the serialise fixed point asserted on accepted input, and Kani proofs that budget arithmetic cannot overflow or under-charge (plan v5).

**Gate:** `Fuzz (*)`, the ClusterFuzzLite job, `fuzz seed replay` in the gate, the Security workflow, the generated security-model table check, a weekly Kani job.

### C11. Performance: the 10/10 bar

1. Published throughput (MB/s) with its conditions, or a recorded decision (D20) that only ratios are published.
2. Allocation-per-node ceiling held by a test.
3. Ratio regressions over the stated threshold fail CI.
4. `tracing` overhead measured with the subscriber off.
5. No quadratic path on any input shape the audit probes cover (F71, F76, F77), each held by a test with a time or memory bound (plan v5).

**Gate:** `Benchmarks compile and run`; `tests/allocations.rs`; the ratio gate, raised each release.

### P4. SEO and AI search: the 10/10 bar

1. Clean `/` and `/fr/` URLs without query parameters; hreflang and canonicals valid.
2. `SoftwareSourceCode` JSON-LD on the homepage, `TechArticle` on guides; the Rich Results test passes; no em dash in any `<title>`.
3. Per-page Markdown at `.md`; `llms.txt` generated at build.
4. A monthly fixed-question AI-answer check logged in section 1.

**Gate:** a site CI job validating JSON-LD, hreflang, titles and `.md` endpoints.

### P5. Site accuracy: the 10/10 bar

1. Every Rust snippet on the site is an included file that CI builds and runs.
2. No banned word (battle-tested, rigorous, blazing, uncompromising, revolutionary) and no em dash in content, checked by a lint.
3. Every number on the site links to how it was measured and carries a date, generated from CI artefacts.

**Gate:** `make check` extended with a snippet run and a word lint.

### P6. Site accessibility: the 10/10 bar

1. WCAG 2.2 AA, zero axe violations on every page in CI.
2. A manual pass per release with NVDA and Firefox and with VoiceOver and Safari; the `/accessibility/` statement records it.

**Gate:** an axe or Pa11y job in the Website workflow.

### P7. Site performance: the 10/10 bar

1. Mobile p75 LCP at most 1.2 s, INP at most 100 ms, CLS at most 0.02.
2. Homepage HTML, CSS and JS at most 100 KB compressed excluding WASM (holds: 19,748 bytes); JS on non-playground pages at most 20 KB.
3. Lighthouse 100 in all four categories.

**Gate:** Lighthouse CI with these budgets as hard failures.

### P8. Conversion: the 10/10 bar

1. A cookieless analytics source exists (D6).
2. Install-command copy rate and playground-run rate tracked against targets (8% and 15% of homepage visits, plan v1), re-baselined after 30 days.

**Gate:** a monthly review recorded in this plan's status log.

### Score history

| Date | Average | Change and reason |
| --- | --- | --- |
| 2026-12-08 | 5.9 | Plan v5 audit at `923fe01`: C10 9 to 4 (F69, F70 CRITICAL in a published release; F73, F75), C11 6 to 4 (F80; F71, F76, F77); the rest unchanged. Five-category audit view: 5.4. Not re-scored after oxml 0.0.21 |
| 2026-12-04 | 6.4 | 15 categories scored, P8 excluded. Since v1: C7 6 to 7 (advisories cleared), C8 6 to 5 (scored family-wide, not core-only), C2 6 to 7, C3 4 to 5, C5 2 to 3, C10 8 to 9 (Security workflows green), P5 5 to 6, P6 and P7 first measured |
| 2026-11-29 | 6.1 | Plan v1: 13 categories scored, 3 excluded |
| 2026-10-05 | 6.5 (site rubric, not comparable) | oxmllib.com plan, its own 8-category site rubric |

## 8. Ceilings code cannot lift

| Item | Today | Ceiling now | What lifts it |
| --- | --- | --- | --- |
| Scorecard Code-Review | 0 (0 of 7 changesets approved) | 0 with one maintainer | A second reviewer |
| Scorecard Contributors | 0 | 0 | Contributors from other organisations |
| Scorecard Branch-Protection (oxml-mcp alert #1, xmlschema) | 8 | 8 with admin bypass (D28) | The owner removing admin bypass, or dismissing the alert as accepted |
| Scorecard overall (C7.L3 asks 9 or more) | 8.2 to 8.3 | below 9 (D26) | The two rows above |
| OpenSSF Best Practices Gold | not measured (57% on 2026-08-28, CLAIMED in `doc/ROADMAP.md`) | two-person review, bus factor above one, independent security review | A second maintainer or an outside audit |
| External adoption | 0 of 11 reverse dependencies outside the maintainer's crates | needs users | Site authority work (WP-W4), a first regulated consumer |
| "Used by" logos | none | none without written permission | Permission from a user |
| `cargo-semver-checks` blocking | report only, `continue-on-error: true` (`ci.yml:381`) | report only before 1.0, by design | The 1.0 release |
| Scan speed from SIMD intrinsics or `std::simd` | not used | none while `forbid(unsafe_code)` holds on stable Rust (plan v5 CUT); SWAR on `u64` words is the safe substitute (WP-PERF1) | A stable, safe SIMD API in `std` |
| Advisory identifiers for GHSA-ccjf-58vf-f66c | CVE requested, no ID yet; rustsec/advisory-db#3732 open (2026-12-08) | assigned by the CVE numbering authority and the RustSec reviewers, not by this project; `cargo audit` flags 0.0.20 only after the RUSTSEC entry merges | Their review |

## 9. Market and alternatives

Downloads from `https://crates.io/api/v1/crates/<name>` and stars from
`gh api repos/<owner>/<repo>`, both 2026-12-04 (VERIFIED), except rows
marked v5, whose downloads (all time / last 90 days) were fetched
2026-12-08 by the plan v5 audit. "Best at" is READ from crate
descriptions and not checked against code; vendor performance claims are
self-reported and unverified. Rows marked v1 are carried from plan v1
and were not re-measured.

| Alternative | Adoption | Best at | Where oxml differs or loses |
| --- | --- | --- | --- |
| quick-xml 0.42.0 (v5) | 616.8M / 211.2M downloads; 1,585 stars (2026-12-04) | Fast pull and event parsing, serde, event writer | Loses on speed (0.089x quick-xml for events, `doc/BENCHMARKS.md`) and adoption; differs with a tree, XPath, DTD and `no_std`; quick-xml needed RUSTSEC-2026-0194 and -0195 for denial of service |
| xml-rs 1.0.0 | 177,579,374 downloads; 118 stars | Pull parser, long history | Differs with tree, XPath, `no_std`, limits |
| roxmltree 0.21.2 (v5) | 126.9M / 55.2M downloads; 546 stars (2026-12-04) | Read-only tree, fast, `nodes_limit` | Loses on tree build speed (0.319x); differs with mutation, serialisation, streaming, XPath and XSD |
| libxml 0.3.28 | 2,966,882 downloads; 96 stars | Full libxml2 through C bindings, XSD and XSLT | Differs with no C and no `unsafe`; loses on XSLT and XSD completeness |
| sxd-xpath 0.4.2 | 2,778,682 downloads | XPath 1.0 over sxd-document | Differs with limits and a maintained tree; candidate differential oracle (WP-X2) |
| xot 0.31.2 | 354,058 downloads | Mutable tree for xee | Differs with XPath 1.0 in-tree, DTD (xot has none) and `no_std`; loses where XPath 2.0 or later is needed |
| xee-xpath 0.1.5 | 189,787 downloads; 505 stars | XPath 3.1 (20,130 of 21,859 QT3 tests, v5) | Loses on XPath version (oxml is 1.0 only, D12); differs with DTD, `no_std` and XSD |
| xmloxide 0.6.0 (v5; new in 2026, the closest rival) | 99k / 55k downloads; 92 stars (2026-12-04) | Pitched as a pure-Rust libxml2 replacement: DTD validation, RelaxNG, Schematron, C14N 1.0 and exclusive C14N, HTML5, catalogs, serde, an `xmllint` CLI and a C API; claims 1727/1727 W3C | Differs with `forbid(unsafe_code)` (xmloxide has only "no unsafe in the public API" plus an FFI feature), `no_std` and MCP; xmloxide had RUSTSEC-2026-0599, a DTD recursion stack overflow, the same class as F70; loses on C14N (D30) |
| simdxml 0.2.1 (v5) | 13k downloads | simdjson-style structural index, XPath 1.0; claims 1.1x to 4.0x quick-xml | Differs with safety, limits and completeness |
| xrust (v1) | not listed | XPath, XQuery, XSLT toward 3.x | Publishes a standards table oxml should match |
| xml-sec 0.7.0 / bergshamra 0.12.2 (v5) | small | C14N, XML-DSig, XML-Enc in pure Rust | A partner for WP-C1 (D3), not a rival |
| libxml2 2.15.4 (C, v5) | not on crates.io | Everything, at C's risk: CVE-2026-0989, -0990, -0992, -11979; "no embargo" policy (June 2025); its maintainer stepped down (2025-09) and published the AGPL fork libxml2-ee; two new maintainers named 2025-12-09 | Differs with memory safety by construction |
| oxml 0.0.21 (for scale) | 14,858 downloads (2026-12-08); 3 stars (2026-12-04) | Section 3 | |

**Gap we can own:** safe, `no_std`, limit-bounded XML with a mutable
tree, XPath 1.0 and XSD validation in one family under one version,
reachable from an LLM agent through MCP, with conformance figures that
CI holds. Plan v5 adds the one claim no rival makes: a proved
resource-bound contract, every recursion, expansion and allocation path
charged to one `Limits` type, held by time-per-byte fuzzing and Kani
proofs and mapped to CWE-611 and CWE-776. It is true only once WP-SEC1
to WP-SEC6 hold.

**Table stakes oxml lacks (plan v5):** a bounded default for every entry
point (F69 to F71, F75; fixed in 0.0.21 and on `feat/v0.0.22`), entity
expansion that is correct as markup (F72), C14N (D30), a competitive
scalar fast path (WP-PERF1), stable error codes (WP-A2) and pre-built
binaries (WP-I2).

| Trend (plan v5, 2026-12-08) | What it means for oxml |
| --- | --- |
| EU Cyber Resilience Act: reporting since 2026-09-11, full application 2027-12-11 | Vulnerability handling, SBOM and support-period evidence become buyer requirements; oxml has SBOM, provenance and private reporting, and lacks a published support period and a CRA evidence page |
| 2026 advisory pattern: unbounded recursion and quadratic paths (quick-xml, xmloxide, libxml2 RelaxNG and catalogs) | "Every path bounded by one `Limits`" is the differentiator only if it is true; F69, F70, F71 and F75 showed it was not |
| E-invoicing: BE B2B Peppol 2026-01-01; FR large and mid-size 2026-09-01, SMEs 2027-09-01; DE issuing from 2027-01-01; ISO 20022 CBPR+ coexistence ended 2025-11-22 | Demand for XSD plus C14N plus Schematron on a safe base; C14N is table stakes in that segment (D30) |
| WASI 0.3 ratified 2026-06-11, `wasm32-wasip3` target | An oxml component for sandboxed hosts is cheap once oxml-wasm is stable; not a priority |
| MCP 2026-07-28 (stateless requests, `server/discover`) | Already gated by passmcp (D24) |
| SLSA 1.2 (Source Track); Scorecard 5.x mapped to OSPS Baseline 2026.02.19 | Track the Source Track in WP-SC7; OSPS Baseline is the checklist to cite |
| Rust stable 1.100.1 (2026-11-25); the repository pins 1.98.0, MSRV 1.89.0 | No action beyond the routine pin bump |

## 10. Work packages

Work package IDs from plan v1 are kept. Packages first written in this
version that would have clashed with a v1 ID were renamed: the draft's
WP-R1 is WP-R2, WP-P1 is WP-P2, WP-W1 is WP-W5, WP-W2 is WP-W6, WP-S1
to WP-S7 are WP-SC1 to WP-SC7, WP-C1 and WP-C2 are WP-G2, WP-C3 is
WP-G3, WP-B1 and WP-B2 are WP-I1 and WP-I2, WP-D1 merged into WP-D2,
WP-X1 into WP-X2, WP-X2 into WP-S2, WP-X5 into WP-B1, WP-X6 into WP-C1
and WP-C2, WP-X3 and WP-X4 are WP-X12 and WP-X13. v1 milestones M0 to
M9 keep their IDs; new milestones start at M10.

Plan v5 (2026-12-08) added WP-SEC1 to WP-SEC6 (the oxml 0.0.21 security
release and its follow-ups), WP-A1 to WP-A3, WP-PERF1 and WP-W7; merged
WP-X3 and the offsets half of WP-P1 into WP-A2; and changed WP-P1,
WP-X2, WP-Q1 and WP-C1 in place. Because oxml took 0.0.21 for the
security release, M11 is 0.0.21 for the six satellites and 0.0.22 for
oxml and the site, and every later milestone moved up one release (M12
is 0.0.23, M17 is 0.0.28 onward).

### Closed and dropped work packages from plan v1

Each kept every field in plan v1 (section 15); listed here so the IDs
stay traceable.

| ID | Title | State | Evidence |
| --- | --- | --- | --- |
| WP-H1 | Clear RUSTSEC-2026-0486 in the core | DONE | CHANGELOG `[0.0.17]` Security (`rustix` 1.1.6); 0 alerts, 2026-12-04 |
| WP-H2 | Clear oxml-mcp advisories and the CodeQL error | DONE | `rmcp` 3.12.0, no `chrono`; no open CodeQL alert in oxml-mcp, 2026-12-04 |
| WP-H3 | Restore lockstep | DONE | family 0.0.17 (2026-12-02), now 0.0.19 on all 8 |
| WP-M1 | XPath budget, entity cache, DTD and stream limits | DONE | CHANGELOG `[0.0.10]`, `[0.0.11]`; `tests/xpath_limits.rs`, `tests/security_budgets.rs`, `tests/parser_hardening.rs` |
| WP-X1 | XPath 1.0 semantics | DONE | CHANGELOG `[0.0.10]`; `tests/xpath_conformance.rs:105-148` |
| WP-T1 | Block relocation, kind gates, name validation, document order | DONE | CHANGELOG `[0.0.10]`; ADR 0008 |
| WP-S1 | Sans-I/O core and chunked agreement | DONE | `stream/machine.rs:107`; `Fuzz (stream_chunked)` |
| WP-R0 | Trusted Publishing, signed tags, SBOM, provenance, locked builds | DONE | CHANGELOG `[0.0.10]`, `[0.0.19]` provenance assets |
| WP-D1 | Documentation corrected from the code | DONE | CHANGELOG `[0.0.10]` |
| WP-E3 | `ns_map!` macro | DROPPED | D10 |
| WP-R1 | CLI install UX, binaries and packaging | DROPPED (split 2026-12-04) | into WP-I1, WP-I2 and WP-K1 so each ships in its own release |
| WP-G1 | Governance and supply-chain files | DROPPED (split 2026-12-04) | into WP-G2, WP-G3, WP-SC2 and WP-SC4 |

### Milestone M10 (0.0.20): fuzzing on every pull request and loose ends

ClusterFuzzLite and the seed replay land in all 7 crates at once
because AGENTS.md 6.1 applies to each; the release fixes already
committed locally ride the same release. Nothing breaks callers.

#### WP-F1. ClusterFuzzLite and stable seed replay in every crate

- **State:** DONE (`.clusterfuzzlite/`, `.github/workflows/fuzz.yml`, `scripts/fuzz-replay.sh`, `scripts/fuzz-seeds.sh` in all 7 crates, `Fuzz (ClusterFuzzLite)` passing on each release PR; released in 0.0.20 on 2026-12-05, VERIFIED)
- **Problem:** F67.
- **Change:** ClusterFuzzLite build and `code-change` run on every pull request from the tracked seeds; `make fuzz-replay` and a `fuzz seed replay` gate step run every seed on stable without cargo-fuzz.
- **Files:** `.clusterfuzzlite/{Dockerfile,build.sh,project.yaml}`, `.github/workflows/fuzz.yml`, `scripts/fuzz-replay.sh`, `scripts/fuzz-seeds.sh`, `scripts/gate.sh`, `Makefile`, `doc/TESTING.md`, `.github/dependabot.yml`.
- **Interface:** a new make target.

```sh
make fuzz-replay
```

- **Test first:** a seed that crashes a deliberately broken target makes `make fuzz-replay` exit non-zero.
- **Done when:** the ClusterFuzzLite job is green on the 0.0.20 release PR in all 7 crates, and `bash scripts/gate.sh` reports `fuzz seed replay ok`.
- **Gate:** the ClusterFuzzLite workflow, made a required check; `scripts/gate.sh`.
- **Breaking:** none.
- **Rollback:** revert the commit; no user data involved.
- **Effort:** S per crate · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-R2. Release fixes committed on the 0.0.20 branches

- **State:** DONE (oxml `b9e5e7e` "test: resolve only real outputs in the provenance test"; oxml-json `30c6bdc` "fix: name the provenance assets with the version"; released in 0.0.20 on 2026-12-05, VERIFIED)
- **Problem:** the provenance test resolved paths that are not real outputs (oxml); oxml-json's provenance assets did not carry the version (commit subjects, READ).
- **Change:** as committed.
- **Files:** as in each commit.
- **Interface:** none.

```text
oxml-json-<version>.sigstore.json, oxml-json-<version>.intoto.jsonl
```

- **Test first:** in each commit (not re-run here).
- **Done when:** the 0.0.20 oxml-json release page lists both assets with the version in the name.
- **Gate:** `release.yml` and its contract tests.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-W5. Versioned playground engine URLs and masthead on oxmllib.com

- **State:** DONE (oxmllib.github.io PR #5, merged as `9db5d7a` and tagged `v0.0.20` on 2026-12-05; the two commits were re-signed as `1a23fb8` and `51b4cb6` before the push; the live playground loads both engine files with `?v=0.0.20`, VERIFIED)
- **Problem:** the playground's WebAssembly engine URLs were not versioned, so a 7-day Cloudflare cache could serve an old engine after a release (CLAIMED, owner's notes).
- **Change:** as committed.
- **Files:** site layouts and playground content, per the commits.
- **Interface:** engine URLs carry the family version.

```text
/assets/wasm/oxml_wasm_bg.wasm?v=0.0.20 (VERIFIED on the live site, 2026-12-05)
```

- **Test first:** the site's `make check` against a build that references an unversioned URL.
- **Done when:** the live playground loads the 0.0.20 engine after the release.
- **Gate:** `Build and gate` (site).
- **Breaking:** none.
- **Rollback:** revert; the cache expires within 7 days.
- **Effort:** S · **Depends on:** WP-F1 release order (the site ships last) · **Owner:** Sebastien Rousseau

#### WP-P2. One implementation plan for the family

- **State:** DONE (this file on oxml `main`; superseded banner on `doc/ROADMAP.md` in all 7 crates, merged for 0.0.20)
- **Problem:** F54; plan v1 lived only as a claude.ai artifact, so this file becomes plan version 2 of it.
- **Change:** add the superseded banner, pointing to this file, to `doc/ROADMAP.md` in oxml-json, oxml-wasm, oxml-cli, oxml-lsp, oxml-mcp and xmlschema; their open items are carried into WP-X7 to WP-X11; the artifact of the same name is republished from this file.
- **Files:** `doc/ROADMAP.md` in six satellites.
- **Interface:** none.

```markdown
> **Superseded on 2026-12-04** by [oxml Implementation Plan](https://github.com/sebastienrousseau/oxml/blob/main/docs/IMPLEMENTATION-PLAN.md).
```

- **Test first:** `grep -L 'Superseded on' */doc/ROADMAP.md` listed six files before the change.
- **Done when:** that command lists none on `main`, and the artifact renders plan version 2.
- **Gate:** none (review).
- **Breaking:** none.
- **Rollback:** remove the banners.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SC1. Remove the unused registry token

- **State:** PARTIAL (secret deleted from all 7 repositories on 2026-12-05, VERIFIED; owner action left: revoke the token on crates.io)
- **Problem:** F53, F68.
- **Change:** delete `CARGO_REGISTRY_TOKEN` from the 7 crate repositories and revoke it on crates.io; keep Trusted Publishing as the only path.
- **Files:** none (repository settings).
- **Interface:** none.

```sh
gh secret delete CARGO_REGISTRY_TOKEN -R sebastienrousseau/<repo>
```

- **Test first:** `gh secret list -R sebastienrousseau/oxml` lists the secret today.
- **Done when:** the secret is absent in all 7 and the token is revoked on crates.io.
- **Gate:** a release-preflight check that fails if the secret exists (proposed).
- **Breaking:** none (no workflow reads it).
- **Rollback:** irreversible for the revoked token; a new token can be issued.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SC5. Confirm Scorecard reads branch protection

- **State:** DONE (Branch-Protection 8 on all 7 crates at the 2026-12-05 runs, VERIFIED)
- **Problem:** F55.
- **Change:** confirm the next scheduled Scorecard run scores Branch-Protection on all 7; if it still errors, check the token's repository access.
- **Files:** `.github/workflows/scorecard.yml` only if the check fails.
- **Interface:** none.

```sh
curl -s https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/oxml
```

- **Test first:** today's API result shows -1 for oxml.
- **Done when:** Branch-Protection is 8 on all 7 crates.
- **Gate:** `Scorecard analysis`.
- **Breaking:** none.
- **Rollback:** none needed.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

### Security release (oxml 0.0.21) and its follow-ups (0.0.22)

The plan v5 audit found two CRITICAL denials of service in oxml 0.0.4
to 0.0.20 (F69, F70), reachable from untrusted input on default
`Limits`. The fixes went out as oxml 0.0.21 through a private advisory
fork on 2026-12-08, outside the milestone sequence; the remaining items
are on `feat/v0.0.22` and ship with the family in 0.0.22. Only WP-SEC4
breaks callers.

#### WP-SEC1. Bound DTD entity validation

- **State:** DONE (bounded in 0.0.21, fix `9371835`, advisory merge `c4aed31`: each entity is checked once per default, and nesting past `max_entity_depth` fails with `EntityLimitExceeded`; the 3 new tests failed before the fix and pass after it, CI passed on Ubuntu, macOS and Windows. Checked iteratively on `feat/v0.0.22`, `864c4d0`, gate green, 2026-12-08, VERIFIED. Ships in 0.0.22)
- **Problem:** F69, F70.
- **Change:** validate each general entity's replacement text once and memoise the result; iterate with an explicit stack, never recursion; charge `max_entity_depth` and `max_entity_expansion` as it goes, and use a set for the cycle check.
- **Files:** `crates/oxml/src/dtd.rs` (`check_att_value`, `expand_pes`), `limits.rs`, `tests/security_budgets.rs`.
- **Interface:** no public API change; a default nested past `max_entity_depth` fails with `EntityLimitExceeded`.

```rust
// dtd.rs: one pass per entity, iterative, charged to Limits
struct EntityCheck<'d> { done: BTreeSet<&'d str>, stack: Vec<(&'d str, usize)>, on_stack: BTreeSet<&'d str> }
```

- **Test first:** the 40-level doubling chain and the 80,000-link chain; each must return a limit error or finish in under 50 ms in a release build, and must not abort; both failed on `923fe01`.
- **Done when:** both tests pass on 3 OSes and on a 2 MB-stack thread; the W3C ratchet is unchanged; the probes are committed as fuzz seeds.
- **Gate:** `tests/security_budgets.rs`, `W3C conformance`, `Fuzz (dtd_grammar)`.
- **Breaking:** none in the API; documents nested past the limit now fail.
- **Rollback:** revert; the advisory stands.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SEC2. Remove the quadratic and unbounded paths

- **State:** DONE (F71 in 0.0.21, `4316073`: 8 references to a 400 KB entity took 12.9 s before and 43 ms after; F76 in 0.0.21, `1059c92`: 4,000 attributes took 451 ms before and 71 ms after, the same as the tree; F78 on `feat/v0.0.22`, `4c3788b`: the entity budget is charged once and limit errors inside PE declarations are reported; F77 on `feat/v0.0.22`, `b9c7865`: the stream name table and entity cache are bounded at 4,096 entries, 200,000 unique names 84 MB before and 1.1 MB after; VERIFIED 2026-12-08. F77 and F78 ship in 0.0.22)
- **Problem:** F71, F76, F77, F78.
- **Change:** find the next CDATA once per `expand_text` call; reuse `SeenAttributes` in `scan.rs`; bound the stream's name table and entity cache; charge expansion only at leaves, not during the validation sub-parse; propagate limit errors from PE-built declarations.
- **Files:** `crates/oxml/src/parser.rs`, `dtd.rs`, `stream/scan.rs`, `tests/security_budgets.rs`.
- **Interface:** none.

```text
4,000 attributes, stream: 451 ms -> 71 ms (tree: same)
```

- **Test first:** each reproduction is a test with a time or memory bound.
- **Done when:** those tests pass; the 4,000-attribute stream case runs within 2x of the tree case.
- **Gate:** `tests/security_budgets.rs`, `Fuzz (stream)`, `Fuzz (stream_chunked)`.
- **Breaking:** none; correct documents that F78 rejected early now parse.
- **Rollback:** revert per fix.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SEC3. Iterative serialiser and an honest round trip

- **State:** DONE (iterative writer in 0.0.21, `9ebbb8a`, output byte-for-byte unchanged: a 200,000-deep chain aborted before and serialises in 0.4 s after; F74 on `feat/v0.0.22`, `ff44621`: `try_to_xml` refuses trees deeper than `max_depth`; VERIFIED 2026-12-08. F74 ships in 0.0.22)
- **Problem:** F73, F74.
- **Change:** `write_node`, `write_element` and `write_children` become one loop over an explicit frame stack, the way `refresh_order` already walks; `try_to_xml` refuses output that could not be parsed back under the default `Limits`.
- **Files:** `crates/oxml/src/serialise.rs`, `tests/`.
- **Interface:** `try_to_xml` returns an error for a tree deeper than `max_depth`.

```rust
doc.try_to_xml() // Err for a tree deeper than max_depth
```

- **Test first:** the 200,000-deep chain (aborted on `923fe01`) and a 300-deep tree that `try_to_xml` accepted.
- **Done when:** a 1,000,000-deep chain serialises without overflow on a 2 MB-stack thread, and the 300-deep case is refused by `try_to_xml`.
- **Gate:** serialiser tests; `Fuzz (mutate)`.
- **Breaking:** `try_to_xml` now refuses trees it used to accept (CHANGELOG under Changed).
- **Rollback:** revert.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SEC4. Bounded XPath by default

- **State:** DONE, breaking (`feat/v0.0.22`, `51d7401`: the fallible entry points are bounded by default; `EvalContext::unbounded`, `xpath_one_with` and `xpath_all_with` opt out; `QueryError::LimitExceeded` added and `QueryError` made `#[non_exhaustive]`; gate green, 2026-12-08, VERIFIED. Ships in 0.0.22)
- **Problem:** F75. Plan v5 left open which entry points become bounded, because the infallible `evaluate` would answer an empty node-set on a limit, a silent wrong answer; the branch bounds the fallible ones. The expression is the caller's, not the attacker's, so this is hardening rather than an embargoed fix.
- **Change:** a default `EvalLimits` on the fallible convenience entry points, with explicit opt-outs.
- **Files:** `crates/oxml/src/xpath/{mod,context,typed}.rs`, `CHANGELOG.md`.
- **Interface:**

```rust
impl EvalContext<'_> { pub fn unbounded(self) -> Self; }
impl Document { pub fn xpath_one_with<T>(&self, expr: &str, limits: EvalLimits) -> Result<T, QueryError>; }
```

- **Test first:** `count(//a[//a[//a]])` on 400 elements (2.49 s on `923fe01`).
- **Done when:** that query returns `LimitExceeded` within 50 ms through every fallible convenience entry point, and the CHANGELOG lists the change under Changed with the opt-out (output-stability rule).
- **Gate:** `tests/xpath_limits.rs`, `Fuzz (xpath_eval)`.
- **Breaking:** yes: heavy queries that worked now return `QueryError::LimitExceeded`; matching on `QueryError` needs a wildcard arm.
- **Rollback:** revert before 0.1.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SEC5. Fuzzing that finds this class

- **State:** DONE (`feat/v0.0.22`, `1025819`: a `dtd_grammar` fuzz target and the serialise round trip asserted in `parse`; two 3-minute runs, 1.04M and 1.67M executions, clean; the round trip holds on all 1,938 accepted W3C documents; VERIFIED 2026-12-08. Ships in 0.0.22)
- **Problem:** F79; the byte-level targets never reached F69 to F71.
- **Change:** a `dtd_grammar` target generating DOCTYPEs with entity chains, PEs and ATTLIST defaults from a small grammar (Godefroid et al. 2008), asserting no panic and a time-per-input-byte ceiling; the `parse` target asserts parse, `to_xml`, parse is a fixed point; a default-settings regression suite, one test per attack class from Späth et al. 2016.
- **Files:** `fuzz/fuzz_targets/dtd_grammar.rs`, `fuzz/fuzz_targets/parse.rs`, `fuzz/Cargo.toml`, `.clusterfuzzlite/`.
- **Interface:** a new fuzz target.

```sh
cargo +nightly fuzz run dtd_grammar -- -max_total_time=180
```

- **Test first:** the target must find F69 on `923fe01` within its 300-second CI budget, then run clean on the fix.
- **Done when:** it runs clean on the fix and is a required check.
- **Gate:** `Fuzz (dtd_grammar)`, ClusterFuzzLite.
- **Breaking:** none.
- **Rollback:** remove the target.
- **Effort:** not estimated in plan v5 · **Depends on:** WP-SEC1 · **Owner:** Sebastien Rousseau

#### WP-SEC6. Disclosure, then proofs

- **State:** PARTIAL (VERIFIED 2026-12-08: GHSA-ccjf-58vf-f66c published 20:01:55 UTC, severity high, CWE-407, CWE-674 and CWE-776, affected `>= 0.0.4, <= 0.0.20`, patched 0.0.21; publishing deleted the temporary private fork. oxml 0.0.21 on crates.io 20:00:55 UTC, GitHub release with checksums, SBOM and provenance 20:01:29 UTC; signed tag on `1afd3e0`, the workstation key added to `.github/allowed_signers` by PR #119. CVE requested, no ID yet; rustsec/advisory-db#3732 open. Not done: the six satellites and the site, ssg's bump (the owner chose not to do it now), Kani proofs, the `SECURITY.md` support period)
- **Problem:** F69 and F70 were live in a published release; F89 (no Kani); no published support period for CRA evidence.
- **Change:** disclosure through a GitHub security advisory and a RUSTSEC request; the family releases in lockstep; Kani harnesses for `Budget::charge` (no overflow, monotone) and for the entity depth counter, run weekly; `SECURITY.md` states a support period (the latest 0.0.x line).
- **Files:** `SECURITY.md`, Kani harnesses for `limits.rs` and `dtd.rs`, a weekly workflow in `.github/workflows/`.
- **Interface:** none.

```sh
cargo kani   # weekly; proves Budget::charge cannot overflow or under-charge
```

- **Test first:** a Kani harness that fails on a deliberately overflowing `charge`.
- **Done when:** the advisory is published (done), `cargo audit` flags 0.0.20, and the Kani job is green.
- **Gate:** a weekly Kani job.
- **Breaking:** none.
- **Rollback:** not applicable to the advisory; remove the job.
- **Effort:** not estimated in plan v5 · **Depends on:** RustSec review; the Kani tool needs approval under AGENTS.md 11 · **Owner:** Sebastien Rousseau

### Milestone M11 (0.0.21 for the six satellites, 0.0.22 for oxml and the site): supply-chain and community files, site credibility

The files and checks the L3 declaration needs, in every member, and the
rest of the site's Phase 0. The six satellites ship 0.0.21 as the M11
release, which restores lockstep with oxml; oxml's M11 files and the
site ship with the whole family in 0.0.22, together with the security
follow-ups above, WP-W7 and the WP-Q1 file ceiling. No library code
change in M11 itself.

#### WP-SC2. REUSE layout, KEYS.asc and a verification guide

- **State:** PARTIAL (oxml DONE on `feat/v0.0.22`, `a5063c4`: `LICENSES/`, SPDX headers, `scripts/check-spdx.py` in the gate and CI, `KEYS.asc`, `doc/VERIFYING.md` verified against v0.0.21, VERIFIED 2026-12-08; the satellites' files in their open 0.0.21 release PRs)
- **Problem:** F37.
- **Change:** `LICENSES/Apache-2.0.txt` and `LICENSES/MIT.txt` in six crates (as oxml-mcp has), a REUSE lint step, and `KEYS.asc` with a guide to verifying tags and provenance.
- **Files:** `LICENSES/`, `KEYS.asc`, `SECURITY.md`, `scripts/gate.sh`, `.github/workflows/ci.yml`.
- **Interface:** none.

```sh
git tag -v v0.0.21 && gh attestation verify oxml-0.0.21.crate --bundle oxml-0.0.21.sigstore.json
```

- **Test first:** Scorecard License is 9 today for oxml.
- **Done when:** License 10 on all 7 crates and the REUSE step passes.
- **Gate:** a REUSE step in each gate (the REUSE tool needs approval under AGENTS.md 11, or an in-house SPDX check).
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-SC3. Committed dependency baseline per lockfile

- **State:** OPEN
- **Problem:** F58.
- **Change:** a `dependency-baseline.txt` per crate listing the third-party packages in `Cargo.lock` (and `fuzz/Cargo.lock`), an inventory giving each one's reason, and a gate step that fails when the list grows.
- **Files:** `dependency-baseline.txt`, `doc/DEPENDENCIES.md`, `scripts/check-dependencies.py`, `scripts/gate.sh`, `ci.yml`.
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

#### WP-SC4. Dependency provenance policy

- **State:** OPEN (D21 option A: `cargo vet`)
- **Problem:** F57.
- **Change:** `cargo vet` with imported audit sets for oxml, xmlschema and oxml-mcp, exemptions regenerated on each dependency change; or an ADR stating why `cargo deny` and `cargo audit` suffice.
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
- **Effort:** M · **Depends on:** D21 · **Owner:** Sebastien Rousseau

#### WP-SC6. Silver badge for oxml-json

- **State:** BLOCKED (owner action on bestpractices.dev)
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

#### WP-G2. Agent, community and developer files with a family layout check

- **State:** PARTIAL (oxml DONE on `feat/v0.0.22`, `a5063c4`: `AGENTS.md`, `SUPPORT.md`, `DEVELOPMENT.md`, `.editorconfig`, `.pre-commit-config.yaml`, `.devcontainer/`, and the issue chooser's question link moved from the disabled Discussions to `SUPPORT.md` (F91), VERIFIED 2026-12-08; the satellites' files in their open 0.0.21 release PRs; `scripts/check-family-layout.py` not yet written)
- **Problem:** F36, F91.
- **Change:** an `AGENTS.md` per member following AGENTS.md's "Start here" shape (what the repository is, its rules, the one command that validates a change, what to leave alone); `SUPPORT.md`, root `DEVELOPMENT.md`, `CITATION.cff`, `.editorconfig`, a pre-commit config and `.devcontainer/` in every crate; a script that fails when a member lacks a file the family table says it has.
- **Files:** those files in oxml, oxml-json, oxml-wasm, oxml-cli, oxml-lsp, xmlschema and (where they apply) oxmllib.github.io; `scripts/check-family-layout.py`; `doc/ECOSYSTEM.md`.
- **Interface:** none.

```sh
python3 scripts/check-family-layout.py
```

- **Test first:** the script fails today on the missing files.
- **Done when:** it passes in every member and runs in each gate.
- **Gate:** `family layout` step.
- **Breaking:** none.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-G3. Required Markdown lint and a README template check

- **State:** OPEN
- **Problem:** F59.
- **Change:** add `Markdown lint` to the required checks; add a script that checks README heading order against `~/Code/README-TEMPLATE.md` (copied in as a fixture) and rejects `{{TOKEN}}`.
- **Files:** `scripts/check-readme-template.py`, `scripts/gate.sh`, `ci.yml`, branch protection settings.
- **Interface:** none.

```sh
python3 scripts/check-readme-template.py README.md
```

- **Test first:** swapping two README headings makes the script fail.
- **Done when:** both are required checks on all 7 crates.
- **Gate:** `Markdown lint`, `README template`.
- **Breaking:** none.
- **Rollback:** remove the checks from protection.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-W0. Finish the site's credibility fixes

- **State:** PARTIAL (v1 done items plus F41 fixed, "Battle-tested" and "2.5x" removed; F42, F43, F44 open, VERIFIED 2026-12-04)
- **Problem:** "Rigorously" and "Rigorous" (`content/conformance.md:70`, `content/schema.md:70`); "O(1)" without method (`content/index.md:95,115,166`); 13 content snippets never compiled, and the two that are only `cargo check`ed.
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

#### WP-W6. Website standard for oxmllib.com

- **State:** OPEN (zone change is the owner's, AGENTS.md 14.3)
- **Problem:** F50, F66.
- **Change:** `docs/WEBSITE-RUNBOOK.md` from WEBSITE-STANDARD part 2, `SECURITY.md` and `CONTRIBUTING.md`, a Scorecard workflow; the owner adds the one-hop `www` redirect rule.
- **Files:** site `docs/WEBSITE-RUNBOOK.md`, `SECURITY.md`, `CONTRIBUTING.md`, `.github/workflows/scorecard.yml`.
- **Interface:** URLs: `http*://www.oxmllib.com/*` to `https://oxmllib.com/${2}` in one hop.

```sh
curl -sI --max-redirs 0 'http://www.oxmllib.com/x/?q=1'   # expect 301 to https://oxmllib.com/x/?q=1
```

- **Test first:** today the command returns a 301 to `https://www.oxmllib.com/x/?q=1`.
- **Done when:** every check in WEBSITE-STANDARD section 7 passes on the live domain and the Scorecard API returns the site.
- **Gate:** `Build and gate`; the runbook's ticks.
- **Breaking:** none.
- **Rollback:** delete the redirect rule.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-W7. oxmllib.com on Cloudflare Workers

- **State:** OPEN (the zone change and the token are the owner's)
- **Problem:** F90.
- **Change:** `wrangler.jsonc` with a workers.dev preview and the oxmllib.com route, deployed by CI, on the same pattern as docs.oxmllib.com through the shared pipelines workflow; GitHub Pages disabled after one release of overlap.
- **Files:** site `wrangler.jsonc`, `.github/workflows/` (replacing `pages.yml`), `docs/WEBSITE-RUNBOOK.md`.
- **Interface:** none for readers; the preview URL on workers.dev.

```sh
npx wrangler deploy --dry-run
```

- **Test first:** the deploy job's dry run fails today (no `wrangler.jsonc`).
- **Done when:** the apex serves from Workers, and Pages is disabled after one release of overlap.
- **Gate:** the site's deploy job.
- **Breaking:** none.
- **Rollback:** point the domain back at Pages during the overlap release.
- **Effort:** not estimated in plan v5 · **Depends on:** owner's zone change and token · **Owner:** Sebastien Rousseau

### Milestone M12 (0.0.23): documentation layout, site foundations, error model and the scalar fast path

A move, not a rewrite: `doc/` becomes `docs/` in every member. Links
into `doc/` from outside break, so the release notes list it. The site
gets its URL, title and CI quality gates. Plan v5 adds the error model
(WP-A2, breaking), tree and XPath hygiene (WP-A3), and the scalar fast
path (WP-PERF1), the first work after the family 0.0.22.

#### WP-D2. Normalise docs layout and remove drift

- **State:** OPEN (D16 option A, D7 option A)
- **Problem:** F33, F34, F40, F60.
- **Change:** `git mv doc docs` in each member with link and script path fixes; delete `doc/HANDOVER.md` (its lessons move to `DEVELOPMENT.md`, WP-G2); merge the two attribute-normalisation test files; codespell with a British-spelling list (D7); `ARCHITECTURE.md` for oxml-mcp.
- **Files:** `doc/` to `docs/`; `README.md`; `scripts/*.py`; `crates/oxml/tests/attribute_normali*.rs`; `.codespellrc`.
- **Interface:** repository paths change from `doc/` to `docs/`.

```text
doc/ROADMAP.md -> docs/ROADMAP.md
```

- **Test first:** `check-doc-links.py` fails after the move until links are fixed; a docs-lint step fails on a `doc/` directory.
- **Done when:** `test -d doc` fails in all 8, the link check passes, one attribute-normalisation test file remains.
- **Gate:** doc link check, docs-lint.
- **Breaking:** external deep links to `doc/` on GitHub (not the crate API).
- **Rollback:** `git mv docs doc` and revert link changes.
- **Effort:** M · **Depends on:** D16, D7 · **Owner:** Sebastien Rousseau

#### WP-W1. Site foundations: clean URLs, titles, CI quality gates

- **State:** PARTIAL (`SoftwareSourceCode` and `SoftwareApplication` JSON-LD live, hreflang and sitemap live; `?lang=` links, em-dash title, no Lighthouse or axe CI remain, VERIFIED 2026-12-04)
- **Problem:** F45, F46, F47; analytics only if cookieless and self-hosted (D6). F50 moved to WP-W6.
- **Change:** drop `?lang=` from `_layouts/header.html:37-38`; a homepage title without an em dash, under 60 characters; Lighthouse CI with the P7 budgets and axe on every page as hard failures; restructure docs into tutorials, how-to, reference and explanation; analytics per D6.
- **Files:** `_layouts/header.html`, `_layouts/*`, `content/index.md`, `.github/workflows/pages.yml`, `lighthouserc.json`.
- **Interface:** URLs `/` and `/fr/` only; old `?lang=` forms redirect.

```sh
npx --yes @lhci/cli@0.15.1 autorun
```

- **Test first:** Lighthouse and axe jobs run against today's build and report the current failures (tools need approval under AGENTS.md 11).
- **Done when:** Lighthouse 100 in four categories, zero axe violations, the Rich Results test passes, no `?lang=` and no em dash in built titles.
- **Gate:** Lighthouse CI and axe jobs, required on the site repository.
- **Breaking:** old `?lang=` URLs redirect.
- **Rollback:** revert the layout commit.
- **Effort:** M (2 weeks part-time, v1 estimate) · **Depends on:** WP-W0, D6 · **Owner:** Sebastien Rousseau

#### WP-A2. Error model before 0.1

- **State:** OPEN (plan v5; absorbs WP-X3 and the offsets half of WP-P1)
- **Problem:** F25, F30, F31, F81, F82, F83: `ErrorKind::Io(String)` loses the source; no stable codes, so oxml-cli and oxml-lsp key on message text; offsets refer to normalised text; public enums are not `#[non_exhaustive]`; free-text reasons; `ExternalSource::fetch` has no error type; `xpath_one` recompiles per call.
- **Change:** typed reason enums replace the `&'static str` payloads; a stable `code()` on every error kind, with a generated reference table; `#[non_exhaustive]` on every public enum listed in F82; a `\r` position map translates offsets back to the input; `ExternalSource::fetch` returns a `Result` with owned or borrowed content and takes a base URI; the XPath compile cache lives in a `Query` helper (not in `Document`, to keep it `Sync`).
- **Files:** `crates/oxml/src/{error,external,encoding,parser}.rs`, `xpath/{context,parser,typed}.rs`, `doc/USER-GUIDE.md`.
- **Interface:**

```rust
#[non_exhaustive] pub struct Error { kind: ErrorKind, offset: usize, source_offset: Option<usize> }
impl Error { pub fn kind(&self) -> &ErrorKind; pub fn code(&self) -> &'static str; pub fn source_offset(&self) -> Option<usize>; }
pub trait ExternalSource: Send + Sync { fn fetch(&self, system_id: &str, base: Option<&str>) -> Result<Option<Cow<'_, str>>, FetchError>; }
```

- **Test first:** a test that every `ErrorKind` has a unique, documented code (fails today: no `code()`); the CRLF probe `<r>\r\n\r\n\r\n<a></b></r>` reports 9 today.
- **Done when:** the code table is generated and checked; the CRLF probe reports offset 12; oxml-cli and oxml-lsp print codes; `cargo-semver-checks` lists exactly the planned breaks.
- **Gate:** `errors.rs` plus the docs drift test; `cargo-semver-checks` report.
- **Breaking:** yes: the error API, `ExternalSource`, and the enums made `#[non_exhaustive]` (CHANGELOG and DEPRECATIONS entries); one breaking error-model change before 0.1, not three.
- **Rollback:** revert before 0.1.
- **Effort:** M (WP-X3's estimate; plan v5 gives none) · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-A3. Tree and XPath correctness and hygiene

- **State:** OPEN (plan v5)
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

#### WP-PERF1. Single-pass scalar fast path

- **State:** IN REVIEW (branch `perf/wp-perf1`, 2026-12-10): all three targets met on x86_64; aarch64 and the CI host not yet re-measured
- **Result (2026-12-10, VERIFIED on an x86_64 Ryzen AI 9 HX 370, rustc 1.98.0, pinned core, median of seven paired runs against the 0.0.22 binary):** tree 0.417x to 0.957x roxmltree, events 0.118x to 0.294x quick-xml; 0.50 to 0.01 allocations per node and 2.75 to 2.13 per event (`tests/allocations.rs`, new ceilings 0.05 and 2.2). The profile put a third of the tree parse in the pre-passes and a fifth of the reader in moving parser state per event; final targets kept as written, since all three were met. Done as eight measured commits: one SWAR pre-pass, one scan for text and `]]>`, ASCII names by table, no construct probe on a complete input, parser state lent by reference, attribute lists reused, one prepare per event, a 64-slot name cache. Not done, with reasons: `Reader::new` still copies (borrowing needs a lifetime on `Reader`, a breaking change for about 1% of its time); stream events keep owned `ExpandedName` (carrying `NameId` breaks `Event`'s public fields; owned events are the remaining 2.13 allocations per event); the tree still owns one copy of its input (`Document` has no lifetime, ADR 0007). Differential checks: property tests against the old normaliser and `Char` check (`tests/single_pass.rs`), and 123,167 inputs (the W3C suite, the fuzz seeds and mutations of each) compared against 0.0.22 for trees, events, errors and offsets with no difference.
- **Problem:** F80; serves C11 and D20.
- **Change:** merge the pre-passes into one; find `\r`, `<`, `&` and quotes 8 bytes at a time with SWAR on `u64::from_le_bytes`, in safe code with no new dependency (Langdale and Lemire 2019; Cameron et al. 2011); copy text in whole segments; an ASCII fast path in the Char check after one UTF-8 validation at the buffer edge (Keiser and Lemire 2021); borrow input when no `\r` is present (`Cow`); carry `NameId` or `Arc<str>` in stream events; reuse per-element scratch buffers. SIMD intrinsics and `std::simd` are out (section 8).
- **Files:** `crates/oxml/src/parser.rs`, `stream/{reader,scan}.rs`, `benches/comparison.rs`, `doc/BENCHMARKS.md`.
- **Interface:** none (stream event types may carry `NameId`).

```sh
cargo bench --bench comparison
```

- **Test first:** record today's ratios on the CI host with the existing paired `benches/comparison.rs`.
- **Done when:** tree build at least 0.5x roxmltree (from 0.319x), events at least 0.25x quick-xml (from 0.089x), at most 0.50 allocations per node (held), no ratio regressing more than 15% (the gate exists); `doc/BENCHMARKS.md` and the site's proof page regenerate from the run. The targets are INFERRED from F80's pass count; set the final numbers after a profile.
- **Gate:** `Benchmarks compile and run`, the ratio gate, `tests/allocations.rs`.
- **Breaking:** none expected.
- **Rollback:** revert.
- **Effort:** not estimated in plan v5 · **Depends on:** none · **Owner:** Sebastien Rousseau

### Milestone M13 (0.0.24): install UX, binaries and the input-frame tokeniser

The CLI and both servers become installable without a Rust toolchain:
new release assets, no API change. Plan v5 adds the input-frame
tokeniser (WP-A1), which carries WP-P1's ATTLIST defaults and changes
trees for entities with markup.

#### WP-I1. Install contract, manpages and completions for oxml-cli

- **State:** OPEN
- **Problem:** F35.
- **Change:** a `GNUmakefile` with `install`/`uninstall` honouring `PREFIX` and `DESTDIR`; a manpage and bash, zsh and fish completions generated from oxml-cli's own argument table at build time (oxml-cli has no third-party dependencies, so the generator is written in-house per AGENTS.md 11 rather than with `clap_mangen` as plan v1 proposed).
- **Files:** `GNUmakefile`, `src/` (argument table), `build.rs` or an `xtask`, `.github/workflows/ci.yml`.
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

#### WP-I2. Pre-built binaries and a release dry run

- **State:** OPEN (D17 option A, oxml-cli first)
- **Problem:** F61.
- **Change:** a build matrix for the D17 targets producing archives with binary, manpage, completions and licences, each in the checksums and provenance; a `workflow_dispatch` input that runs everything except upload.
- **Files:** `.github/workflows/release.yml` in oxml-cli, then oxml-lsp and oxml-mcp.
- **Interface:** new release assets.

```text
oxml-cli-0.0.24-x86_64-unknown-linux-musl.tar.gz
```

- **Test first:** a dry run asserts the expected asset list and fails today.
- **Done when:** the 0.0.24 release pages list the archives and a musl binary runs in a bare container.
- **Gate:** release dry-run job on the release PR.
- **Breaking:** none.
- **Rollback:** delete the extra assets.
- **Effort:** L · **Depends on:** D17, WP-I1 · **Owner:** Sebastien Rousseau

#### WP-SC7. Signed and immutable releases

- **State:** OPEN (rises with each release; immutability under D19 option B)
- **Problem:** F56.
- **Change:** keep provenance on every release (Signed-Releases reaches 10 when the last five releases all carry it, at 0.0.23 by INFERRED count); if D19 is B, create releases as drafts, audit, publish, and enable immutable releases.
- **Files:** `.github/workflows/release.yml`.
- **Interface:** none.

```sh
gh api repos/sebastienrousseau/oxml/immutable-releases --jq .enabled
```

- **Test first:** Scorecard Signed-Releases is 2 today.
- **Done when:** Signed-Releases 10 on all 7 crates.
- **Gate:** `Scorecard analysis`.
- **Breaking:** none.
- **Rollback:** disable immutable releases (published ones stay immutable: irreversible per release).
- **Effort:** S · **Depends on:** D19 · **Owner:** Sebastien Rousseau

#### WP-A1. One input-frame tokeniser for tree and stream

- **State:** OPEN (plan v5; carries the ATTLIST defaults of WP-P1)
- **Problem:** F72, F87, F28.
- **Change:** the tokeniser reads from a stack of input frames, so an entity reference pushes its replacement text as a frame and markup inside it is parsed as markup; entity depth equals the stack height, charged to `Limits`; the tree builder consumes the same event driver as `scan.rs`, which retires the copied `collapse`, end-tag and Char-check code; `probe.rs` stays, held by a property test across chunk sizes on DTD-heavy input; declared ATTLIST defaults are applied on the frames (XML 1.0 section 5.1); `parser.rs` is split under 500 lines per file in the same change.
- **Files:** `crates/oxml/src/{parser,dtd}.rs` (split), `stream/{scan,machine,probe}.rs`, `tree/`.
- **Interface:** internal; trees change for documents whose entities contain markup or whose DTD declares defaults.

```rust
struct Frames<'a> { stack: Vec<Frame<'a>> }            // bottom = document, above = entity text
struct Frame<'a> { text: Cow<'a, str>, pos: usize, entity: Option<NameId> }
trait Sink { fn event(&mut self, ev: Event<'_>) -> Result<(), Error>; }  // TreeBuilder and stream Core both implement it
```

- **Test first:** `<!ENTITY e "<b>x</b>">` yields an element `b` (fails today); the W3C suite must not lose a test; the stream and tree fuzz agreement continues; the serialise fixed point (WP-SEC5) and characterisation tests land before the refactor.
- **Done when:** those tests pass, the W3C ratchet is unchanged or better, and no source file in `crates/oxml/src` the change touches exceeds 500 lines.
- **Gate:** `W3C conformance`, `Fuzz (stream_chunked)`, `Fuzz (dtd_grammar)`, `Complexity ratchet`.
- **Breaking:** yes: trees for entities with markup, and defaulted attributes (CHANGELOG under Changed).
- **Rollback:** revert the tokeniser change; it is independent of M13's binaries work.
- **Effort:** L, the largest item in the plan · **Depends on:** WP-SEC5 · **Owner:** Sebastien Rousseau

### Milestone M14 (0.0.25): packaging and proof pages

The channels chosen in D18, and site proof pages generated from CI.

#### WP-K1. Packaging channels

- **State:** OPEN (D18: Homebrew tap and npm first)
- **Problem:** F62.
- **Change:** `pkg/` per chosen channel, `docs/packaging.md` for packagers, and a CI job installing each package in a container; publishing to a new registry is an owner action.
- **Files:** `pkg/`, `docs/packaging.md`, `.github/workflows/packaging.yml`.
- **Interface:** install commands per channel.

```sh
brew install sebastienrousseau/tap/oxml-cli   # if D18 picks Homebrew
```

- **Test first:** the packaging job fails with no `pkg/`.
- **Done when:** two channels install the 0.0.25 binaries in CI.
- **Gate:** `Packaging`.
- **Breaking:** none.
- **Rollback:** remove the formula or package; published npm versions cannot be reused.
- **Effort:** L · **Depends on:** WP-I2 · **Owner:** Sebastien Rousseau

#### WP-W2. Proof pages generated from CI

- **State:** OPEN (pages exist but are hand-written, F48; `/index.md` 404, F49)
- **Problem:** F48, F49.
- **Change:** core CI publishes JSON artefacts (W3C counts, XSD counts, fuzz targets, dependency count, bench ratios and any WP-B1 figure); the site build reads them and stamps each number with date and link; `.md` endpoints for every page; the benchmarks page shows rows oxml loses.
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
- **Effort:** M (2 weeks, v1 estimate) · **Depends on:** WP-W0, WP-X2 · **Owner:** Sebastien Rousseau

### Milestone M15 (0.0.26): plan v1 milestones M2 and M4 leftovers, conformance, verification

The proof plan v1 asked for (v1 M2) and the rest of the streaming core
(v1 M4), plus the conformance gaps. WP-X12 and any bug WP-X2 finds may
change output: each change is listed in the CHANGELOG under the
output-stability rule. Plan v5 adds verification work that has no work
package ID of its own:

- **Bounded-by-construction contract:** an ADR, and `doc/SECURITY-MODEL.md` rewritten as a table of every recursive or expanding path, the `Limits` field that bounds it and the test, fuzz target or Kani proof that holds it; the table is generated and checked in CI; a CRA evidence page on oxmllib.com (SBOM, provenance, advisory process, support period) before 2027-12-11.
- **Kani proofs:** WP-SEC6's second half.
- **Weekly cargo-mutants** on `tree`, `xpath` and `serialise`, with a committed missed-mutant baseline that only shrinks (F89).
- **A `wasm32-unknown-unknown` `cargo check`** in core CI (F89). Miri on `--lib` is kept, not expanded.

#### WP-X2. Differential XPath harness

- **State:** OPEN (F23, F24 re-verified 2026-12-04; method changed by plan v5)
- **Problem:** the v1 M2 gate ("differential harness green") was never built; XPath fuzzing draws from `const EXPRS` (`fuzz/fuzz_targets/xpath_eval.rs:26`).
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

#### WP-X3. Typed errors, error codes and an XPath compile cache

- **State:** DROPPED (merged into WP-A2, M12, by plan v5 on 2026-12-08: one breaking error-model change before 0.1, not three; the `translate()` half of F31 was already DONE, `xpath/functions.rs:381`)
- **Problem:** F25, F31; now owned by WP-A2.

#### WP-S2. `futures-io` adapter and real tracing

- **State:** OPEN (F26, F27 re-verified 2026-12-04)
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

#### WP-P1. Parser leftovers from the 2026-10-06 audit

- **State:** OPEN (narrowed by plan v5: the ATTLIST defaults (F28) land on WP-A1's input frames in M13, because applying them needs the expansion path F72 fixes; the offsets half (F30, now VERIFIED as F81) moved to WP-A2; F29 partly READ)
- **Problem:** external fetch uncached per reference (F29).
- **Change:** re-run the remaining audit probes; for each that reproduces, cache `ExternalSource::fetch` per system id within one parse and charge the budget before normalising.
- **Files:** `crates/oxml/src/{parser,dtd,external}.rs`.
- **Interface:** none beyond WP-A2's `ExternalSource`.

```rust
// one fetch per system id per parse, charged to Limits before normalising
```

- **Test first:** one test per probe; each must fail on today's `main` before its fix, or the finding is closed as WRONG-PREMISE.
- **Done when:** the probes pass and the W3C ratchet is unchanged or better.
- **Gate:** `W3C conformance`, `external.rs`, `errors.rs`.
- **Breaking:** none (the ATTLIST-defaults break moved to WP-A1).
- **Rollback:** revert per fix.
- **Effort:** M · **Depends on:** WP-X2, WP-A1, WP-A2 · **Owner:** Sebastien Rousseau

#### WP-B1. Absolute throughput

- **State:** OPEN (D20 option C: ratios only; F32 open since 0.0.6)
- **Problem:** only ratios exist.
- **Change:** per D20, record MB/s with `scripts/record-throughput.sh` on a quiet host with hardware, Rust version and date, feeding WP-W2; or mark the absolute figure DROPPED and say so in `doc/BENCHMARKS.md`, the README and the site.
- **Files:** `doc/BENCHMARKS.md`, `README.md`, `benches/`.
- **Interface:** none.

```sh
scripts/record-throughput.sh   # refuses above 0.20 load per core
```

- **Test first:** the script refuses on a loaded machine (its existing behaviour).
- **Done when:** a dated result with its conditions is committed, or the decision is recorded.
- **Gate:** `Benchmarks compile and run`; a scheduled job if a host exists.
- **Breaking:** none.
- **Rollback:** delete the result file.
- **Effort:** S once decided · **Depends on:** D20 · **Owner:** Sebastien Rousseau

#### WP-X12. xmlschema: redefine and substitution groups

- **State:** OPEN
- **Problem:** F63.
- **Change:** enforce `xs:redefine` and substitution groups; ratchet the XSD baseline upward.
- **Files:** xmlschema `src/`, `conformance/baselines/`.
- **Interface:** `support::unsupported()` reports fewer constructs.

```rust
xmlschema::support::unsupported(&schema) // no longer lists substitutionGroup
```

- **Test first:** a W3C test using `substitutionGroup` that fails today.
- **Done when:** the decided pass rate rises and the baseline is updated in the same commit.
- **Gate:** `W3C XSD conformance`.
- **Breaking:** documents previously accepted may be rejected (output-stability rule): listed in the CHANGELOG.
- **Rollback:** revert.
- **Effort:** L · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-X13. The 28 undecided W3C XML tests

- **State:** OPEN
- **Problem:** F64.
- **Change:** decide per group: support namespace-off parsing, Namespaces 1.1, or more encodings, or record each as a feature boundary in an ADR.
- **Files:** `crates/oxml/src/`, `doc/CONFORMANCE.md`, an ADR.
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

### Milestone M16 (0.0.27): plan v1 milestones M6 and M7

D2 option D defers C14N, and D30 (open since plan v5) asks the owner to
re-decide it; the function registry (D22) and `graft` go ahead.
Additive.

#### WP-C1. C14N 1.0, 1.1 and Exclusive

- **State:** DEFERRED (D2 option D: no buyer; built under D3 option A if a user asks). Plan v5 asks the owner to re-decide (D30, recommendation: build C14N 1.0 and exclusive C14N after WP-A1), because xmloxide and xml-sec ship it and Peppol, XAdES and ISO 20022 signing need exclusive C14N
- **Problem:** regulated pipelines (ISO 20022, PEPPOL, SAML) need canonicalisation before signature verification; oxml has none (`grep -ri c14n` finds only XPath "canonical" rendering, READ 2026-12-04).
- **Change:** `oxml::c14n` over the tree and serialiser; signature verification through `xml-sec` (D3 option A), possibly as a separate crate; a consumer such as an oxml-cli `canonicalise` command.
- **Files:** `crates/oxml/src/c14n/*` or a new `oxml-c14n` crate.
- **Interface:**

```rust
pub fn canonicalise(doc: &Document, root: NodeId, mode: C14nMode, out: &mut impl Write) -> Result<(), C14nError>;
```

- **Test first:** the W3C C14N test vectors; all fail today (no module).
- **Done when:** 100% of the W3C C14N vectors pass with the denominator published.
- **Gate:** a C14N conformance job.
- **Breaking:** none (additive).
- **Rollback:** remove the module or crate before 0.1.
- **Effort:** L · **Depends on:** D2, D3 · **Owner:** Sebastien Rousseau

#### WP-C2. Function registry, streaming XPath subset, event writer, LSP hooks

- **State:** OPEN (the registry first, D22; kept by plan v5. The streaming subset, one shared NFA for forward-axis paths after YFilter (Diao et al. 2003), waits for the oxml-cli `--stream` consumer)
- **Problem:** functions dispatch through a compile-time enum with no extension point; no streaming XPath for oxml-cli and oxml-mcp; no event writer; no incremental re-parse for oxml-lsp.
- **Change:** a `FunctionRegistry` consulted by `EvalContext`; `XPath::is_streamable` and `StreamMatcher`; `stream::Writer`; re-parse hooks; each ships with a consumer in the family.
- **Files:** `crates/oxml/src/xpath/{context,functions}.rs`, `stream/writer.rs`.
- **Interface:**

```rust
EvalContext::new().with_functions(&registry)
```

- **Test first:** a test registering `ext:upper()` that fails to compile today.
- **Done when:** oxml-cli uses `StreamMatcher` for `--stream`; oxml-lsp uses the re-parse hooks.
- **Gate:** feature powerset and consumer tests.
- **Breaking:** none (additive).
- **Rollback:** remove before 0.1.
- **Effort:** L · **Depends on:** WP-X2 · **Owner:** Sebastien Rousseau

#### WP-E1. Graft a subtree from another document

- **State:** OPEN (F51 re-verified 2026-12-04)
- **Problem:** no way to copy a subtree between documents; the easy implementation silently adopts the target's prefix bindings and changes meaning.
- **Change:** `Document::graft` interns names and namespaces from the source and re-prefixes on collision so URIs are preserved.
- **Files:** `crates/oxml/src/tree/mutate.rs`, `tree/names.rs`, `tests/tree_mutation.rs`, `fuzz/fuzz_targets/mutate.rs`.
- **Interface:**

```rust
pub fn graft(&mut self, parent: NodeId, source: &Document, root: NodeId) -> Result<NodeId, NodeError>;
```

- **Test first:** graft a subtree declaring `xmlns:p="urn:a"` under a parent where `p` means `urn:b`; assert every grafted node keeps `urn:a`. Fails today (no method).
- **Done when:** the test passes; the mutate fuzzer grafts between two documents and the round-trip invariant holds.
- **Gate:** `tree_mutation.rs`, `Fuzz (mutate)`.
- **Breaking:** none (additive).
- **Rollback:** remove before 0.1.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-E2. oxml-serde

- **State:** DEFERRED (D4 option B)
- **Problem:** no serde path from XML to Rust types; it must not enter the core (D9).
- **Change:** a new crate depending on oxml, joining the lockstep family.
- **Files:** a new repository `oxml-serde`.
- **Interface:**

```rust
pub fn from_subtree<T: DeserializeOwned>(doc: &Document, root: NodeId) -> Result<T, Error>;
```

- **Test first:** round-trip a struct with attributes, text and repeated children.
- **Done when:** published in lockstep with the family.
- **Gate:** its own CI on the family template.
- **Breaking:** none.
- **Rollback:** yank; no core impact.
- **Effort:** M · **Depends on:** D4 · **Owner:** Sebastien Rousseau

### Milestone M17 (0.0.28 onward): satellite features and site experience

Carried from the six satellite `doc/ROADMAP.md` files, all re-verified
OPEN on 2026-12-04 (READ), and plan v1's site phases 3 and 4. One
satellite per release. Plan v5 adds one optional item with no work
package ID: a WASI 0.3 component (`wasm32-wasip3` build of oxml-wasm)
after WP-X10, only if a host asks.

#### WP-X7. oxml-mcp: streaming checks and a document handle

- **State:** OPEN (`grep oxml::stream` in oxml-mcp `src/` finds none)
- **Problem:** `xml_check` and `xml_inspect` parse the whole tree; every call re-parses its document.
- **Change:** stream `xml_check` and `xml_inspect`; add an opt-in handle with bounded server-side state.
- **Files:** oxml-mcp `src/`, `doc/TOOL-DESIGN.md`, threat model.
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

#### WP-X8. oxml-cli: streaming check, exit statuses, document namespaces

- **State:** OPEN (no `stream::` use in oxml-cli `src/`; statuses 0, 1, 2 per its ROADMAP)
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
- **Effort:** M · **Depends on:** WP-I1 · **Owner:** Sebastien Rousseau

#### WP-X9. oxml-lsp: incremental sync, schema diagnostics, completion

- **State:** OPEN (`textDocumentSync` is 1, full, at `src/lsp.rs:191`; no xmlschema dependency)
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

#### WP-X10. oxml-wasm: node handles

- **State:** OPEN (queries return strings, `src/lib.rs:69`)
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

#### WP-X11. oxml-json: number fidelity, streaming reader, borrowed parsing measurement

- **State:** OPEN (`Number(f64)` at `src/lib.rs:53`)
- **Problem:** integers beyond 2^53 change value; no streaming reader; borrowed parsing unmeasured.
- **Change:** a type that says when a number is not exact; a streaming reader; a paired owned and borrowed benchmark before any lifetime change.
- **Files:** oxml-json `src/`, `benches/parse.rs`.
- **Interface:**

```rust
pub enum Json { Number(f64), /* plus an exactness signal, shape to be decided */ }
```

- **Test first:** `2^53 + 1` round-trips to a different value today.
- **Done when:** the round-trip test passes or the loss is reported by type.
- **Gate:** `Test (*)`, `Fuzz (parse)`.
- **Breaking:** yes if `Json` changes: CHANGELOG and deprecation entry.
- **Rollback:** revert.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-W3. Site experience: homepage, playground, design tokens

- **State:** PARTIAL (playground share links and CLI hints, `llms.txt`, per plan v1; not re-verified beyond the live pages in section 5)
- **Problem:** plan v1's homepage order and component list are not fully in place; design direction decided (D5 option B).
- **Change:** under D5 option B, apply the homepage order and components (code block with copy and run, URL-synced tabs, limitation callouts, status badges, proof cards) on the current theme; a starter gallery; one-line MCP install configs. Under option A, add the dark editorial tokens after WP-W2 holds.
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
- **Effort:** L (3 weeks, v1 estimate) · **Depends on:** WP-W1, WP-W2, D5 · **Owner:** Sebastien Rousseau

#### WP-W4. Site authority and freshness

- **State:** OPEN (0 external reverse dependencies; no translation check in `scripts/`, VERIFIED 2026-12-04)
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
- **Effort:** M, then monthly · **Depends on:** WP-W2 · **Owner:** Sebastien Rousseau

### Continuous (every release)

#### WP-Q1. Shrink the complexity backlog worst-first

- **State:** PARTIAL (oxml 65 to 22 offenders by plan v1, 22 on 2026-12-04, 20 on `feat/v0.0.22` on 2026-12-08, VERIFIED; xmlschema 40, oxml-json 2, three satellites 1 each, oxml-wasm 0; the file ceiling, added by plan v5, is not yet enforced)
- **Problem:** F39, led in oxml on 2026-12-04 by `DtdParser::parse_attlist_decl` (cyclomatic 17) and `parse_doctype` (15); F88, files over 500 lines with no per-file ceiling in `scripts/check-complexity.py`.
- **Change:** each release refactors at least the worst offender in oxml and xmlschema below every ceiling, with characterisation tests first, and regenerates the baseline to record the improvement only. Plan v5 adds a 500-line file ceiling to `check-complexity.py` with a committed baseline, shrunk worst-first (`parser.rs`, `dtd.rs`), in 0.0.22.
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

## 11. Release map

| Release | Milestone | Work packages | Breaking | Categories lifted | Target |
| --- | --- | --- | --- | --- | --- |
| 0.0.20 | M10 | F1, R2, W5, P2, SC1, SC5, Q1 | No | C6, C10, C2 | released 2026-12-05 (SC1 waits on the owner) |
| 0.0.21 (oxml only) | Security release | SEC1 (bounded, still recursive), SEC2 (F71, F76), SEC3 (F73), SEC6 (the advisory); plus the merged docs-host move and cloudcdn images | No public API change; an ATTLIST default nested past `max_entity_depth` now fails with `EntityLimitExceeded` | not re-scored | released 2026-12-08 |
| 0.0.21 (six satellites) | M11 | SC2, G2 and the rest of M11 as each release PR carries it | No | C7, C8, C1 | release PRs open 2026-12-08: oxml-json, xmlschema, oxml-wasm, then oxml-lsp, oxml-cli, oxml-mcp |
| 0.0.22 (whole family) | M11 for oxml and the site; security follow-ups | oxml: SC2, G2, SEC1 (iterative), SEC2 (F77, F78), SEC3 (F74), SEC4, SEC5; SC3, SC4, SC6, G3, W0, W6, W7; Q1 with the file ceiling | Yes: fallible XPath entry points bounded by default, `QueryError` `#[non_exhaustive]` (SEC4) | C7, C8, C10, C1, P5 | after the six satellite releases; the oxml branch is ready (2026-12-08) |
| 0.0.23 | M12 | D2, W1, A2, A3, PERF1, Q1 | Yes: error API (A2), repository paths | C2, C6, C11, P4, P6, P7 | 2027-01 (INFERRED) |
| 0.0.24 | M13 | I1, I2, SC7, A1, Q1 | Yes: trees for entities with markup, and defaulted attributes (A1) | C3, C4, C9 | 2027-01 (INFERRED) |
| 0.0.25 | M14 | K1, W2, Q1 | No | C5, P5 | 2027-02 (INFERRED) |
| 0.0.26 | M15 | X2 (XPress method), S2, P1 (fetch cache), B1, X12, X13, SEC6 Kani, cargo-mutants, the bounded-contract ADR, Q1 | Yes (planned: X12 output stability) | C9, C11, C6, C10 | 2027-02 (INFERRED) |
| 0.0.27 | M16 | C2, E1, Q1, the D30 outcome (C1 and E2 deferred) | No (additive) | C9 | 2027-03 (INFERRED) |
| 0.0.28 onward | M17 | X7 to X11, W3, W4, Q1; optional WASI 0.3 component | X8, X11 possible | product features, P8 | one satellite per release |

Target months stay with their milestone (M12's 2027-01 is now
0.0.23's), so the shift adds no new date. Plan v5's own map put M13 and
M14 in 0.0.25 to 0.0.27, and WP-A1 and WP-PERF1 together in 0.0.24; the
2026-12-08 release decision (M12 is 0.0.23) and the next step
(WP-PERF1 first after 0.0.22) supersede it.

**This week:** merge the six satellite 0.0.21 release PRs in order
(oxml-json, xmlschema, oxml-wasm, then oxml-lsp, oxml-cli, oxml-mcp);
release the family at 0.0.22; then start WP-PERF1. Owner actions: revoke
the old crates.io token (WP-SC1); watch the CVE ID and
rustsec/advisory-db#3732 (WP-SEC6); decide D30.

## 12. Risks

| Risk | Likelihood | Impact | Mitigation | Trigger to act |
| --- | --- | --- | --- | --- |
| `SCORECARD_TOKEN` expires 2027-03-03 and Branch-Protection returns to an internal error | High (fixed date) | Low | Renew in February 2027 | Calendar date 2027-02-15, or Branch-Protection -1 on any run |
| Scheduled Security runs go red unnoticed again (18 days in November 2026, plan v1) | Medium | Medium | Treat a red scheduled run as a same-day fix | Any red scheduled run on `main` |
| One maintainer: bus factor 1 | High | High | `AGENTS.md`, `DEVELOPMENT.md` (WP-G2), runnable gates, this plan in the repository | Any gap in releases over 30 days |
| Lockstep releases of 8 members each cost a release in unchanged members; the family is out of lockstep since oxml 0.0.21 (2026-12-08) | High | Low | Scripted release order (core, then xmlschema, oxml-wasm, oxml-lsp, then oxml-cli, oxml-mcp, then site); the six satellite 0.0.21 PRs restore it | A member left at an older version |
| ClusterFuzzLite finds crashes that block the 0.0.20 release | Medium | Medium | Fix forward on the branch; commit each crashing input as a seed | A red ClusterFuzzLite job |
| The differential harness finds many differences and delays 0.0.26 | Medium | Medium | Known-differences file with reasons; ship the job non-blocking first, then required | More than 20 unexplained differences |
| C14N or signature work starts with no user asking | Low | High | D2 option D; WP-C1 DEFERRED | A C14N branch without an issue asking for it |
| Site redesign displaces proof work | Medium | Medium | D5 option B; proof gates before design | Design PRs before WP-W2 is DONE |
| The `doc/` to `docs/` move breaks inbound links | Medium | Low | Release notes list the moved paths (D16 option A) | A 404 reported on a `doc/` link |
| New packaging channels add maintenance per release | Medium | Medium | D18 limits channels; generated from the release build | A channel lagging a release |
| The old crates.io token is used before it is revoked | Low | High | Secrets deleted 2026-12-05; owner revokes it (WP-SC1) | Any crates.io publish not from `release.yml` |
| Dependents stay on a vulnerable oxml: F69 and F70 were live in 0.0.4 to 0.0.20 (oxml had 13,038 downloads at the audit, 14,858 on 2026-12-08; ssg and five other maintainer crates depend on it) | Medium | High | 0.0.21 published with the advisory a minute after crates.io had it (2026-12-08); the satellites and the site follow in 0.0.21 and 0.0.22; ssg's bump is deferred by the owner; dependents pick up 0.0.21 only through their own version requirements | `cargo audit` cannot flag 0.0.20 until rustsec/advisory-db#3732 merges |
| Bounded XPath by default rejects heavy queries that worked (WP-SEC4, in 0.0.22) | Medium | Medium | `EvalContext::unbounded`, `xpath_one_with` and `xpath_all_with`; generous defaults; a CHANGELOG entry with the migration | A report of a query that worked in 0.0.21 |
| WP-A1 is a large tokeniser change, so a regression in a conformance-critical path is possible | Medium | High | The W3C ratchet, stream and tree fuzz agreement, the serialise fixed point (WP-SEC5) and characterisation tests land before the refactor | Any W3C test lost, or a stream and tree disagreement |
| Breaking releases in a row (0.0.22 XPath limits, 0.0.23 errors, 0.0.24 trees) | High | Medium | Each is pre-0.1 and listed under Changed with a migration; batch everything breaking before a 0.1 that freezes it | A user reporting churn |
| WP-PERF1's ratio targets miss | Medium | Low | Ratios only (D20); the plan claims nothing until measured; competing with quick-xml on raw speed stays out of scope (section 13) | A profile showing the targets unreachable without `unsafe` |
| Deferred scope creeps in | Low | Medium | C14N (D30), serde (D4), XPath 2 or 3 (D12), Schematron, the WASI component and the streaming XPath subset each wait for a consumer or a decision | Work on any of them without a decision or a consumer |

## 13. Not in this plan

- XSLT, XPath 2.0 or 3.1 (D12; xee exists), and error recovery for malformed documents (`doc/ROADMAP.md`, "Not planned").
- Competing with quick-xml on raw streaming speed.
- Fetching anything over the network or filesystem from the parser: the property that makes XXE impossible.
- Structural editing tools in oxml-mcp (its ROADMAP: it would change the threat model).
- An `ns_map!` macro (D10).
- zh-CN, Japanese or German site translations until a named reviewer exists (2026-10-05 site plan rule).
- Carousels, 3D or WebGL heroes, auto-playing video and chat widgets on the site; copying another brand's typeface, colours or imagery.
- Telemetry or network calls in any crate; any paid tier or gated feature (D2 option D).
- C14N and XML signatures until D30 is decided (D2, D22).
- SIMD intrinsics and `std::simd`: they need `unsafe` or nightly; SWAR on `u64` gets most of the scan win in safe stable code (plan v5).
- Succinct or compressed tree indexes (Navarro and Sadakane, TALG 2014; SXSI, ICDE 2010) and Sparser- or Mison-style pre-filters: no memory benchmark shows the arena is the limit, and no consumer in the family (plan v5).
- HTML5 parsing and a C API: no consumer, and contrary to the safety stance (plan v5).

## 14. Definition of done

The plan is complete when:

- every category in section 7 meets its 10/10 bar on the default branch;
- every bar's gate is a required status check;
- the last two releases kept every category (no waivers);
- every claim in the README and docs points to the test or benchmark that
  proves it;
- the section 8 ceilings are lifted or still recorded with their reason.

## 15. Sources and plan history

- oxml Implementation Plan, version 1 (claude.ai artifact): <https://claude.ai/artifact/L52qsxSRpgJjSHykbCRhmY> (read 2026-12-04).
- oxml Deep-Dive Audit and Roadmap (2026-10-06), the ergonomics premise check against 0.0.8 (2026-09) and the oxmllib.com 10/10 plan (2026-10-05): the sources plan v1 merged, cited there (not re-read 2026-12-04).
- IMPLEMENTATION-PLAN-TEMPLATE.md: `~/Code/IMPLEMENTATION-PLAN-TEMPLATE.md` (read 2026-12-04).
- Repository Gold Standard: `~/Code/REPO-STANDARD.md` (read 2026-12-04).
- AGENTS.md: `~/Code/AGENTS.md` (read 2026-12-04).
- Website standard: `~/Code/WEBSITE-STANDARD.md` (read 2026-12-04).
- Superseded plan: `doc/ROADMAP.md` at `8a09b6e` (read 2026-12-04), and the six satellite `doc/ROADMAP.md` files (read 2026-12-04).
- OpenSSF Scorecard API: <https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/oxml> (read 2026-12-05).
- crates.io API: <https://crates.io/api/v1/crates/oxml> (read 2026-12-05).
- Live site <https://oxmllib.com/> (fetched 2026-12-04); GitHub REST API, `sebastienrousseau/*` repositories (read 2026-12-04).
- oxml Implementation Plan, version 5 (claude.ai artifact, same URL as version 1): the 2026-12-08 audit at `923fe01` and its status after oxml 0.0.21 (read 2026-12-08).
- GitHub security advisory GHSA-ccjf-58vf-f66c: <https://github.com/sebastienrousseau/oxml/security/advisories/GHSA-ccjf-58vf-f66c> (published 2026-12-08); RustSec pull request rustsec/advisory-db#3732: <https://github.com/rustsec/advisory-db/pull/3732> (open on 2026-12-08).
- Research cited by plan v5 (citations checked 2026-12-08):
  - Li, Rigger, "Finding XPath Bugs in XML Document Processors via Differential Testing", ICSE 2024, <https://doi.org/10.1145/3597503.3639208> (WP-X2).
  - Gottlob, Koch, Pichler, "Efficient Algorithms for Processing XPath Queries", ACM TODS 30(2), 2005, <https://doi.org/10.1145/1071610.1071614> (F75, WP-A3).
  - Späth, Mainka, Mladenov, Schwenk, "SoK: XML Parser Vulnerabilities", USENIX WOOT 2016 (WP-SEC5).
  - Godefroid, Kiezun, Levin, "Grammar-based Whitebox Fuzzing", PLDI 2008, <https://doi.org/10.1145/1375581.1375607>; Aschermann et al., "NAUTILUS", NDSS 2019, <https://doi.org/10.14722/ndss.2019.23412> (WP-SEC5).
  - Langdale, Lemire, "Parsing Gigabytes of JSON per Second", VLDB J. 28(6), 2019, <https://doi.org/10.1007/s00778-019-00578-5>; Cameron et al., "Parallel Scanning with Bitstream Addition: An XML Case Study", Euro-Par 2011, <https://doi.org/10.1007/978-3-642-23397-5_2> (WP-PERF1).
  - Keiser, Lemire, "Validating UTF-8 In Less Than One Instruction Per Byte", SPE 51(5), 2021, <https://doi.org/10.1002/spe.2920> (WP-PERF1).
  - Diao et al., "Path Sharing and Predicate Evaluation for High-Performance XML Filtering" (YFilter), ACM TODS 28(4), 2003, <https://doi.org/10.1145/958942.958947> (WP-C2).
  - VanHattum et al., "Verifying Dynamic Trait Objects in Rust", ICSE-SEIP 2022 (Kani), <https://doi.org/10.1145/3510457.3513031> (WP-SEC6).
  - McKeeman, "Differential Testing for Software", Digital Technical Journal 10(1), 1998; Claessen, Hughes, QuickCheck, ICFP 2000 (WP-SEC5's serialise fixed point).

| Plan version | Date | Change |
| --- | --- | --- |
| 1 | 2026-11-29 | First plan on the standard template, published as the claude.ai artifact; merged the 2026-10-06 audit, the ergonomics premise check and the 2026-10-05 oxmllib.com plan; audit at `1f850d9`, v0.0.13 |
| 2 | 2026-12-04 | Moved to `docs/IMPLEMENTATION-PLAN.md`; re-verified every v1 item at `550e7c9` (`origin/main`) and `feat/v0.0.20`, v0.0.19; merged `doc/ROADMAP.md` and the six satellite roadmaps; scored family-wide. ID mapping from the unmerged draft of this version: decisions D1 to D15 became D2, D16 to D22, D1 and D23 to D28 in that order; findings F1 to F28 became F53 to F68 or merged into F23, F27, F32, F35, F36, F37, F39, F40 and F50; work packages as listed at the top of section 10 |
| 3 | 2026-12-05 | Recorded the owner's decisions D2 to D7, D16 to D22 and D29 (D2 option D, the rest as recommended); rewrote status, commercial lens, work-package states, release map and risks to match; WP-F1, WP-R2 and WP-P2 DONE, WP-SC1 PARTIAL |
| 4 | 2026-12-05 | Status after the 0.0.20 release on all 8 members: WP-W5 and WP-SC5 DONE, WP-SC1 waits only on the token revocation; measures re-taken; release map and next step moved to 0.0.21 |
| 5 | 2026-12-08 | Audit at `923fe01` against the 2027 bar (published first as the claude.ai artifact, folded into this file the same day): findings F69 to F90 (F91 added after the release); C10 9 to 4 and C11 6 to 4, average 6.4 to 5.9; D30 opened; WP-SEC1 to WP-SEC6, WP-A1 to WP-A3, WP-PERF1 and WP-W7 added; WP-X3 merged into WP-A2; WP-P1, WP-X2, WP-Q1 and WP-C1 changed; market, trends and research added. Then oxml 0.0.21 (security only, GHSA-ccjf-58vf-f66c) took the M11 version for oxml: M11 is 0.0.21 for the six satellites and 0.0.22 for oxml and the site, and M12 to M17 moved up one release (0.0.23 to 0.0.28 onward). Status from `feat/v0.0.22`: WP-SEC1 to WP-SEC5 DONE, WP-SEC6, WP-SC2 and WP-G2 PARTIAL |
