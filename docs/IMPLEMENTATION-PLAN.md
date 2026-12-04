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
| As of | 2026-12-04 |
| Baseline | `sebastienrousseau/oxml` at `550e7c9` (`origin/main`), release 0.0.19; local `feat/v0.0.20` at `1845745` |
| Scope | The oxml lockstep family: oxml (core), oxml-json, oxml-wasm, xmlschema, oxml-cli, oxml-lsp, oxml-mcp and oxmllib.github.io (oxmllib.com) |
| Owner | Sebastien Rousseau |
| Next review | At the 0.0.20 release or 2027-01-03, whichever comes first |
| Plan version | 2 (history in section 15) |
| View | <https://claude.ai/artifact/L52qsxSRpgJjSHykbCRhmY> |

## 1. Status

### Status on 2026-12-04

All eight members shipped 0.0.19 on 2026-12-03 with signed tags, SLSA
provenance assets and branch protection, and every hygiene count is zero
apart from one deliberate Scorecard ceiling: plan v1's milestone M0
(advisories, CodeQL, lockstep) is done. 0.0.20 is in progress on local
`feat/v0.0.20` branches: ClusterFuzzLite on every pull request, a
stable-toolchain fuzz seed replay in the gate, two release fixes and two
site fixes. After 0.0.20 the plan turns to the two weakest categories,
packaging (C5) and install UX (C3), to the site's open credibility work
(P5) and then to the correctness and feature work carried from plan v1
and `doc/ROADMAP.md`.

| Measure | Value | How it was measured |
| --- | --- | --- |
| Release | 0.0.19 on all 8 members, published 2026-12-03 | `gh release view v0.0.19 -R sebastienrousseau/<repo> --json name,publishedAt`, 2026-12-04 (VERIFIED) |
| Category average | 6.4 / 10 (15 categories scored, 1 excluded as unmeasured) | Section 7, scored 2026-12-04 |
| OpenSSF Scorecard | 8.3 (oxml, oxml-wasm, oxml-cli, oxml-lsp, oxml-mcp), 8.2 (oxml-json, xmlschema), not published (site) | `https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/<repo>`, runs of 2026-12-03 and 2026-12-04 (VERIFIED) |
| Open Dependabot alerts | 0 on all 8 | `gh api repos/sebastienrousseau/<repo>/dependabot/alerts?state=open --jq length`, 2026-12-04 (VERIFIED) |
| Open code-scanning alerts | 1 (oxml-mcp `BranchProtectionID`, a section 8 ceiling); 0 elsewhere | `gh api .../code-scanning/alerts?state=open`, 2026-12-04 (VERIFIED) |
| Open secret-scanning alerts, issues, PRs | 0, 0, 0 on all 8 | `gh api .../secret-scanning/alerts`, `gh issue list`, `gh pr list`, 2026-12-04 (VERIFIED) |
| Default-branch CI | green on all 8 (latest run of each workflow on `main`) | `gh run list --branch main --limit 6`, 2026-12-04 (VERIFIED) |
| crates.io downloads, all time | oxml 12,670; xmlschema 6,162; oxml-json 1,060; oxml-mcp 208; oxml-cli 187; oxml-lsp 166; oxml-wasm 154 | `https://crates.io/api/v1/crates/<name>`, 2026-12-04 (VERIFIED) |
| oxml reverse dependencies | 11, none outside the maintainer's crates (ssg, rss-gen, sitemap-gen, metadata-gen, staticdatagen, wiserone and five family members) | `https://crates.io/api/v1/crates/oxml/reverse_dependencies`, 2026-12-04 (VERIFIED count; ownership as classified in plan v1, READ) |
| W3C XML conformance (oxml) | 100% of 2,557 decided, 98.9% coverage of 2,585 | `doc/CONFORMANCE.md:24-25`, gated by the required `W3C conformance` job (READ) |
| W3C XSD conformance (xmlschema) | 96.1% of decided tests in the 39,420-test suite | xmlschema `README.md:165`, gated by the required `W3C XSD conformance` job (READ) |
| Complexity backlog | oxml 22, xmlschema 40, others 0 to 2 functions over a ceiling | `tail -n +2 complexity-baseline.tsv \| grep -c .`, 2026-12-04 (VERIFIED); oxml unchanged since plan v1 |

| Milestone or work item | State | Evidence | What is left |
| --- | --- | --- | --- |
| v1 M0 hygiene (WP-H1, WP-H2, WP-H3) | DONE | 0 Dependabot and 0 vulnerability alerts on all 8; oxml-mcp `rmcp` 3.12.0 and no `chrono` in `Cargo.lock`; every member at 0.0.19 (2026-12-04, VERIFIED) | Nothing |
| v1 M1, M3, M5 | DONE | as in plan v1 (WP-M1, WP-T1, WP-R0) | Nothing |
| v1 M2 XPath proof | PARTIAL | semantics shipped 0.0.10 (WP-X1); no differential harness (F23) | WP-X2, WP-X3 |
| v1 M4 streaming core | PARTIAL | `Core` at `stream/machine.rs:107` (WP-S1 DONE); no `futures-io` (F27) | WP-S2, WP-P1, WP-B1 |
| v1 M6 differentiators | BLOCKED | none in `crates/oxml/src` (READ 2026-12-04) | D2, then WP-C1, WP-C2 |
| v1 M7 ergonomics | PARTIAL | no `fn graft` (VERIFIED `grep`, 2026-12-04) | WP-E1, WP-E2 |
| v1 M8 oxmllib.com | PARTIAL | F41 fixed, `SoftwareSourceCode` JSON-LD live; F42 to F49 partly open (section 6) | WP-W0 to WP-W4 |
| v1 M9 layout, packaging, governance | OPEN | split into WP-D2, WP-G2, WP-G3, WP-SC2, WP-SC4, WP-I1, WP-I2, WP-K1 | All |
| M10 / WP-F1 ClusterFuzzLite and seed replay | PARTIAL | signed commit "ci: fuzz pull requests with ClusterFuzzLite" on local `feat/v0.0.20` in all 7 crates (oxml `cd19122`); replay passes in all 7, ClusterFuzzLite build passes on the image's `nightly-2025-09-05` (2026-12-04, VERIFIED) | Push, release PR, the `Fuzz (ClusterFuzzLite)` check green |
| M10 / WP-R2 release fixes already committed | PARTIAL | oxml `b9e5e7e`, oxml-json `30c6bdc`, re-signed from `8a09b6e` and `1d65a56` (`git log origin/main..`, 2026-12-04) | Push with the release PR |
| M10 / WP-W5 site engine URLs and masthead | PARTIAL | oxmllib.github.io `c1b0478`, `7154b9c` on local `feat/v0.0.20` | Push with the release PR |
| M10 / WP-P2 one plan for the family | PARTIAL | this file; superseded banner on `doc/ROADMAP.md` in all 7 crates (signed commits on local `feat/v0.0.20`, 2026-12-04) | Push with the release PRs |
| M10 / WP-SC1 unused registry token | BLOCKED | `CARGO_REGISTRY_TOKEN` secret listed in all 7 crate repos | Owner deletes the secrets |
| M11 to M17 | OPEN | Section 10 | All |

**Next:** 0.0.20 (M10). First task: push the seven `feat/v0.0.20`
branches and open one release PR per member.

### Earlier status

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

| ID | Question | Options | Recommendation | Blocks |
| --- | --- | --- | --- | --- |
| D2 | What are the commercial model and investment bounds (pillars 4 and 5), and does milestone M6 serve one? | A: open core (free parser, tree, XPath 1.0; paid C14N and XML-DSig pack); B: paid support and assurance for regulated users; C: hosted validation through oxml-mcp; D: none, a pure library | None: the repositories hold no evidence for any of them, and the owner's rule is to ask rather than assume. Until then build only free seams (function registry) that keep every option open | WP-C1, WP-C2, WP-K1 ordering |
| D3 | C14N and signatures: build on our tree, or wrap `xml-sec`? | A: C14N 1.0, 1.1 and Exclusive in oxml, cryptography through `xml-sec`; B: implement cryptography too | A: AGENTS.md 11.3 keeps cryptographic primitives as vetted dependencies | WP-C1 |
| D4 | Build `oxml-serde` now? | A: an eighth crate now; B: defer until a user asks; C: drop | B: nobody has asked for it (no issue open, 2026-12-04) | WP-E2 |
| D5 | Site visual direction | A: the dark editorial redesign from the 2026-10-05 site plan; B: keep the current theme and spend the effort on proof pages | B first, A only after the proof gates hold | WP-W3 |
| D6 | Site analytics | A: self-hosted cookieless analytics; B: none, Search Console and crates.io only | A only if cookieless and self-hosted, else B; P8 stays unmeasured until one is chosen (no analytics script on `/`, VERIFIED 2026-12-04) | WP-W1, P8 |
| D7 | One English variant | A: British (-ise, matching `serialise` in the API); B: American | A: the public API already uses `SerialiseOptions`; two test files differ only in spelling (F34) | WP-D2 |
| D16 | Rename `doc/` to `docs/` in all 8 members, as REPO-STANDARD.md category 2 requires? | A: rename everywhere in one release, with the link check updated; B: keep `doc/` and record the exception in an ADR; C: rename the core only | A: one move per repository, checked by the existing `check-doc-links.py`; external links to `doc/` on GitHub break, so release notes say so | WP-D2 |
| D17 | Which binaries ship pre-built, for which targets? | A: oxml-cli, oxml-mcp, oxml-lsp on linux gnu and musl (x86_64, aarch64), macOS (both), Windows; B: oxml-cli only; C: none, `cargo install` only | A for oxml-cli first, then the two servers, because editors and MCP clients install binaries rather than build them | WP-I2 |
| D18 | Which packaging channels first? | Homebrew tap; nixpkgs or a flake; AUR; deb and rpm; npm for oxml-wasm; a GHCR image for oxml-mcp | Homebrew tap and npm first (the two audiences with no Rust toolchain), deb and rpm after; each new registry is an owner action | WP-K1 |
| D19 | Turn on GitHub immutable releases? | A: on now; B: on after the release workflow creates a draft, audits it and then publishes; C: keep off | B: AGENTS.md section 3 invariant 5 edits a release after publishing, which an immutable release refuses | WP-SC7 |
| D20 | Where does the absolute throughput figure come from? | A: an owner-run quiet machine; B: a paid larger GitHub runner; C: publish ratios only and drop the absolute claim | C unless the owner has a quiet machine: `scripts/record-throughput.sh` has refused on every attempt since 0.0.6 (`doc/BENCHMARKS.md:6`) | WP-B1 |
| D21 | Approve `cargo-vet` as a CI tool (AGENTS.md section 11)? | A: approve; B: keep `cargo deny` and `cargo audit` only and record why | A for the three crates with the largest lockfiles (oxml-mcp 117, oxml 101, xmlschema 53 registry packages) | WP-SC4 |
| D22 | Which differentiator ships first, once D2 allows? | C14N; an XPath function registry; a streaming XPath subset; an event writer | The function registry first (a free seam under D2), C14N first once D2 names a buyer (INFERRED from plan v1's ordering) | WP-C1, WP-C2 |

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
| D28 | Branch protection on all 8 mains: 1 approval, last-push approval, signed commits, strict checks, admin bypass | 2026-12-03 | Section 8 (oxml-mcp alert #1); release PRs merge with `--admin` |

## 3. Summary

- **What:** a pure-Rust XML stack (parser, tree, streaming reader and
  XPath 1.0 in `oxml`; XSD validation in `xmlschema`) with no `unsafe`,
  no network or file access in the parser, and `no_std` support, shipped
  with a CLI, an LSP server, an MCP server, WebAssembly bindings and a
  website as one versioned family.
- **Where it stands:** 6.4 against a target of 10, held back most by
  packaging and distribution (C5, 3) and by build and install UX and
  community files (C3 and C8, 5 each), with site performance (P7, 5)
  the lowest site category.
- **What changes:** pre-built binaries with generated manpages and
  completions for oxml-cli (WP-I1, WP-I2), packaging channels (WP-K1),
  the community and supply-chain files the L3 declaration needs (WP-G2,
  WP-SC2, WP-SC3), and the site's remaining credibility fixes (WP-W0).
- **Why now:** the family is at zero open alerts, issues and PRs, so
  the next releases can go to category gaps instead of hygiene; the
  `SCORECARD_TOKEN` expires 2027-03-03.
- **Cost:** eight milestones over 0.0.20 to 0.0.27 (INFERRED: one
  milestone per release, effort per work package in section 10).

## 4. Commercial lens

| Pillar | Answer |
| --- | --- |
| What | XML parsing, XPath 1.0 and XSD validation in safe Rust, with XXE impossible by construction (no file or socket code in the parser, `doc/ROADMAP.md` scorecard, READ), and the same engine reachable from a shell, an editor, a browser and an LLM agent. A paid tier could begin at C14N and signature verification, extension function packs through a registry, or hosted validation through oxml-mcp; none is decided (D2). |
| Why us | The W3C XML and XSD conformance ratchets gated in CI, eight fuzz targets required on every oxml pull request, and the maintainer's ISO 20022 work in the pain001 family (AGENTS.md section 3, READ), a natural first consumer. |
| Why now | MCP's 2026-07-28 specification is new and oxml-mcp is gated against it by passmcp (D24); oxml-mcp holds a Glama listing graded A on 2026-12-03 (CLAIMED, owner's notes). Plan v1 cited libxml2 losing its maintainer in 2025, quick-xml RUSTSEC-2026-0194 and -0195 (July 2026), ISO 20022 on Swift since November 2025 and the German e-invoicing mandate of January 2027 (CLAIMED, not re-checked). |
| Why this investment | Not defined (D2). This plan limits itself to work that makes existing claims checkable or makes the tools installable without a Rust toolchain; M6 does not start until D2 names a buyer. |
| Expected returns | Not defined (D2). Measurable adoption today: crates.io downloads and reverse dependencies (section 1), 0 outside the maintainer's own crates. |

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
findings first raised in this version start at F53. Plan v1's own
"Fixed by" for a closed finding is kept; open ones point to the work
package that now owns them.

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

### Open

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed by |
| --- | --- | --- | --- | --- | --- | --- |
| F23 | MEDIUM | C9 | No differential XPath harness against libxml2 or sxd-xpath; the v1 M2 gate was never built | `grep -ri differential` in oxml finds none, 2026-12-04 | VERIFIED | WP-X2 |
| F24 | MEDIUM | C9 | XPath fuzzing draws expressions from a fixed list | `fuzz/fuzz_targets/xpath_eval.rs:26` `const EXPRS` | READ (was CLAIMED in v1) | WP-X2 |
| F25 | MEDIUM | C6 | `ErrorKind::Io(String)` drops the source chain; no stable error codes for CLI and LSP | `crates/oxml/src/error.rs:102`; no `fn code(` | READ | WP-X3 |
| F26 | MEDIUM | C11 | `tracing` is 8 spans with few fields; no overhead benchmark | span count 3 + 2 + 1 + 1 + 1 across `xpath/mod.rs`, `stream/reader.rs`, `stream/async_reader.rs`, `serialise.rs`, `parser.rs` | READ (count), CLAIMED (rest) | WP-S2 |
| F27 | LOW | C9 | No `futures-io` adapter for the sans-I/O `Core` | `crates/oxml/Cargo.toml:35-47` features: std, libm, xpath, async, tracing | READ | WP-S2 |
| F28 | MEDIUM | C9 | ATTLIST defaults are parsed and discarded (XML 1.0 section 5.1) | `crates/oxml/src/dtd.rs:192` "used for nothing yet"; `:1076` `let _ = self.parse_default_decl(dtd)?` | READ (was CLAIMED in v1) | WP-P1 |
| F29 | MEDIUM | C11 | `ExternalSource::fetch` is called per reference with no per-parse cache | call sites `parser.rs:859`, `parser.rs:2417`, `dtd.rs:1361`; no cache in `external.rs` | READ (call sites), INFERRED (no cache elsewhere) | WP-P1 |
| F30 | MEDIUM | C9 | Error offsets on CRLF and decoded input refer to normalised text | audit `parser.rs:190-203` (2026-10-06) | CLAIMED | WP-P1 |
| F31 | LOW | C11 | `Document::xpath_one` recompiles on every call; `translate()` is no longer O(len x from) (`BTreeMap`, `xpath/functions.rs:381`) | `xpath/typed.rs:187`, no cache | READ | WP-X3 |
| F32 | MEDIUM | C11 | Ratios measured, no absolute MB/s ever recorded | `doc/BENCHMARKS.md:6,25` | READ | WP-B1 |
| F33 | LOW | C2 | `doc/HANDOVER.md` describes the 2026-08-23 branches; `doc/ROADMAP.md` now carries the superseded banner | `doc/HANDOVER.md:3` | READ | WP-D2 |
| F34 | LOW | C6 | Two near-duplicate test files, `attribute_normalisation.rs` and `attribute_normalization.rs` | `crates/oxml/tests/` | VERIFIED | WP-D2 |
| F35 | MEDIUM | C3 | oxml-cli has no `GNUmakefile` install contract, no generated manpage or completions, and no staged-install smoke test (narrowed in v2; binaries and packaging moved to F61 and F62) | file listing; `Cargo.toml` has no generator | VERIFIED | WP-I1 |
| F36 | MEDIUM | C8 | `AGENTS.md` exists only in oxml-mcp (oxml declares L3 and `core` in `.compliance.yml`); `SUPPORT.md`, root `DEVELOPMENT.md`, `.editorconfig`, a pre-commit config and `.devcontainer/` are absent in all 8; `CITATION.cff` only in oxml | file listing, 2026-12-04 | VERIFIED | WP-G2 |
| F37 | LOW | C7 | No `KEYS.asc` (keys only in `.github/allowed_signers`), no REUSE metadata or lint; Scorecard License 9 in six crates where oxml-mcp's `LICENSES/` scores 10 | file listing; Scorecard API 2026-12-03 | VERIFIED | WP-SC2 |
| F39 | MEDIUM | C6 | Committed complexity baselines: xmlschema 40, oxml 22, oxml-json 2, oxml-cli, oxml-lsp and oxml-mcp 1 each, oxml-wasm 0 | `tail -n +2 complexity-baseline.tsv \| grep -c .` | VERIFIED | WP-Q1 |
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

## 7. Scorecard and the 10/10 bar

Scored 2026-12-04 for the family as a whole: a category scores what its
weakest member earns, since the members ship as one version. Plan v1's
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
| C10 | Security hardening (v1 P3) | 9 | `#![forbid(unsafe_code)]` CI-checked, `Limits` with three profiles, XPath compile and evaluation budgets, no I/O in the parser, eight fuzz targets in oxml and one or two per satellite, Security workflows green again, `doc/ASSURANCE-CASE.md` and `doc/SECURITY-MODEL.md`; F67 | `Forbid unsafe`, `Fuzz (*)`, `Miri`, `cargo audit` |
| C11 | Performance (v1 P2) | 6 | 0.50 allocations per node held by a test (`tests/allocations.rs`), paired ratios against quick-xml and roxmltree; no absolute figure (F32); F26, F29, F31 | `Benchmarks compile and run` |
| P4 | SEO and AI search | 7 | hreflang en, fr and x-default, sitemap, `SoftwareSourceCode` and `SoftwareApplication` JSON-LD, `/llms.txt` and `/llms-full.txt` live (VERIFIED 2026-12-04); loses for F45, F46, F49; no CI gate | none |
| P5 | Site accuracy | 6 | v1's Phase 0 further along: F41 fixed, "Battle-tested" and "2.5x" gone; F42, F43, F44, F48 remain | `make check` (partial) |
| P6 | Site accessibility | 6 | `ssg`'s scan reports 0 issues over 38 pages against WCAG 2.2 (local build, 2026-12-03); `/accessibility/` statement live; no axe or manual pass, not a CI gate (F47) | none |
| P7 | Site performance | 5 | Homepage HTML, CSS and JS 19,748 bytes compressed (budget 100 KB), JS 3,240 bytes (budget 20 KB) (VERIFIED 2026-12-04); LCP, INP and CLS not measured; no Lighthouse CI | none |
| P8 | Conversion | excluded | not measured: no analytics source exists (D6) | none |

Average of the 15 scored categories: (8 + 7 + 5 + 6 + 3 + 8 + 7 + 5 +
8 + 9 + 6 + 7 + 6 + 6 + 5) / 15 = 96 / 15 = 6.4.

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

**Gate:** `Fuzz (*)`, the ClusterFuzzLite job, `fuzz seed replay` in the gate, the Security workflow.

### C11. Performance: the 10/10 bar

1. Published throughput (MB/s) with its conditions, or a recorded decision (D20) that only ratios are published.
2. Allocation-per-node ceiling held by a test.
3. Ratio regressions over the stated threshold fail CI.
4. `tracing` overhead measured with the subscriber off.

**Gate:** `Benchmarks compile and run`; `tests/allocations.rs`.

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

## 9. Market and alternatives

Downloads from `https://crates.io/api/v1/crates/<name>` and stars from
`gh api repos/<owner>/<repo>`, both 2026-12-04 (VERIFIED). "Best at" is
READ from crate descriptions and not checked against code. Rows marked
v1 are carried from plan v1 and were not re-measured.

| Alternative | Adoption | Best at | Where oxml differs or loses |
| --- | --- | --- | --- |
| quick-xml 0.42.0 | 606,327,710 downloads; 1,585 stars | Fast pull and event parsing, serde | Loses on speed (0.089x quick-xml for events, `doc/ROADMAP.md`) and adoption; differs with a tree, XPath and limits enforced before advisories |
| xml-rs 1.0.0 | 177,579,374 downloads; 118 stars | Pull parser, long history | Differs with tree, XPath, `no_std`, limits |
| roxmltree 0.21.2 | 123,585,611 downloads; 546 stars | Read-only tree, fast | Loses on speed (0.319x for the tree); differs with mutation, serialisation, streaming and XPath |
| libxml 0.3.28 | 2,966,882 downloads; 96 stars | Full libxml2 through C bindings, XSD and XSLT | Differs with no C and no `unsafe`; loses on XSLT and XSD completeness |
| sxd-xpath 0.4.2 | 2,778,682 downloads | XPath 1.0 over sxd-document | Differs with limits and a maintained tree; candidate differential oracle (WP-X2) |
| xot 0.31.2 | 354,058 downloads | Mutable tree for xee | Differs with XPath 1.0 in-tree and `no_std`; loses where XPath 2.0 or later is needed |
| xee-xpath 0.1.5 | 189,787 downloads; 505 stars | XPath 3.1 | Loses on XPath version (oxml is 1.0 only, D12) |
| xmloxide 0.6.0 | 96,945 downloads; 92 stars | not read | not compared |
| xrust (v1) | not listed | XPath, XQuery, XSLT toward 3.x | Publishes a standards table oxml should match |
| xml-sec / bergshamra (v1) | small | C14N, XML-DSig, XML-Enc in pure Rust | A partner for WP-C1 (D3), not a rival |
| oxml 0.0.19 (for scale) | 12,670 downloads; 3 stars | Section 3 | |

**Gap we can own:** safe, `no_std`, limit-bounded XML with a mutable
tree, XPath 1.0 and XSD validation in one family under one version,
reachable from an LLM agent through MCP, with conformance figures that
CI holds.

## 10. Work packages

Work package IDs from plan v1 are kept. Packages first written in this
version that would have clashed with a v1 ID were renamed: the draft's
WP-R1 is WP-R2, WP-P1 is WP-P2, WP-W1 is WP-W5, WP-W2 is WP-W6, WP-S1
to WP-S7 are WP-SC1 to WP-SC7, WP-C1 and WP-C2 are WP-G2, WP-C3 is
WP-G3, WP-B1 and WP-B2 are WP-I1 and WP-I2, WP-D1 merged into WP-D2,
WP-X1 into WP-X2, WP-X2 into WP-S2, WP-X5 into WP-B1, WP-X6 into WP-C1
and WP-C2, WP-X3 and WP-X4 are WP-X12 and WP-X13. v1 milestones M0 to
M9 keep their IDs; new milestones start at M10.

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

- **State:** PARTIAL (`.clusterfuzzlite/`, `.github/workflows/fuzz.yml`, `scripts/fuzz-replay.sh`, `scripts/fuzz-seeds.sh` committed and signed on local `feat/v0.0.20` in all 7 crates with the CHANGELOG `[0.0.20]` entry; replay and ClusterFuzzLite build VERIFIED locally 2026-12-04; not pushed)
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

- **State:** PARTIAL (oxml `b9e5e7e` "test: resolve only real outputs in the provenance test"; oxml-json `30c6bdc` "fix: name the provenance assets with the version"; re-signed 2026-12-04, unpushed)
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

- **State:** PARTIAL (`c1b0478` "fix: version the playground engine URLs", `7154b9c` "fix: keep the masthead to one row on laptops" on local `feat/v0.0.20`; unpushed)
- **Problem:** the playground's WebAssembly engine URLs were not versioned, so a 7-day Cloudflare cache could serve an old engine after a release (CLAIMED, owner's notes).
- **Change:** as committed.
- **Files:** site layouts and playground content, per the commits.
- **Interface:** engine URLs carry the family version.

```text
/playground/oxml_wasm_bg.wasm?v=0.0.20 (shape INFERRED; see c1b0478)
```

- **Test first:** the site's `make check` against a build that references an unversioned URL.
- **Done when:** the live playground loads the 0.0.20 engine after the release.
- **Gate:** `Build and gate` (site).
- **Breaking:** none.
- **Rollback:** revert; the cache expires within 7 days.
- **Effort:** S · **Depends on:** WP-F1 release order (the site ships last) · **Owner:** Sebastien Rousseau

#### WP-P2. One implementation plan for the family

- **State:** PARTIAL (this file; superseded banner on `doc/ROADMAP.md` in all 7 crates, 2026-12-04; unpushed)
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

- **State:** BLOCKED (owner action: deleting a repository secret)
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

- **State:** NEXT (Branch-Protection -1 on five crates at the 2026-12-03 run)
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

### Milestone M11 (0.0.21): supply-chain and community files, site credibility

The files and checks the L3 declaration needs, in every member, and the
rest of the site's Phase 0. No library code change, so nothing breaks
callers.

#### WP-SC2. REUSE layout, KEYS.asc and a verification guide

- **State:** OPEN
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

- **State:** BLOCKED (D21)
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

- **State:** OPEN
- **Problem:** F36.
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

### Milestone M12 (0.0.22): documentation layout and site foundations

A move, not a rewrite: `doc/` becomes `docs/` in every member. Links
into `doc/` from outside break, so the release notes list it. The site
gets its URL, title and CI quality gates.

#### WP-D2. Normalise docs layout and remove drift

- **State:** BLOCKED (D16, D7)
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
- **Problem:** F45, F46, F47; analytics undecided (D6). F50 moved to WP-W6.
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

### Milestone M13 (0.0.23): install UX and binaries

The CLI and both servers become installable without a Rust toolchain.
New release assets; no API change.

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

- **State:** BLOCKED (D17)
- **Problem:** F61.
- **Change:** a build matrix for the D17 targets producing archives with binary, manpage, completions and licences, each in the checksums and provenance; a `workflow_dispatch` input that runs everything except upload.
- **Files:** `.github/workflows/release.yml` in oxml-cli, then oxml-lsp and oxml-mcp.
- **Interface:** new release assets.

```text
oxml-cli-0.0.23-x86_64-unknown-linux-musl.tar.gz
```

- **Test first:** a dry run asserts the expected asset list and fails today.
- **Done when:** the 0.0.23 release pages list the archives and a musl binary runs in a bare container.
- **Gate:** release dry-run job on the release PR.
- **Breaking:** none.
- **Rollback:** delete the extra assets.
- **Effort:** L · **Depends on:** D17, WP-I1 · **Owner:** Sebastien Rousseau

#### WP-SC7. Signed and immutable releases

- **State:** OPEN (rises with each release; immutability waits on D19)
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

### Milestone M14 (0.0.24): packaging and proof pages

The channels chosen in D18, and site proof pages generated from CI.

#### WP-K1. Packaging channels

- **State:** BLOCKED (D2, D18)
- **Problem:** F62.
- **Change:** `pkg/` per chosen channel, `docs/packaging.md` for packagers, and a CI job installing each package in a container; publishing to a new registry is an owner action.
- **Files:** `pkg/`, `docs/packaging.md`, `.github/workflows/packaging.yml`.
- **Interface:** install commands per channel.

```sh
brew install sebastienrousseau/tap/oxml-cli   # if D18 picks Homebrew
```

- **Test first:** the packaging job fails with no `pkg/`.
- **Done when:** two channels install the 0.0.24 binaries in CI.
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

### Milestone M15 (0.0.25): plan v1 milestones M2 and M4 leftovers, conformance

The proof plan v1 asked for (v1 M2) and the rest of the streaming core
(v1 M4), plus the conformance gaps. WP-X3 and WP-P1 may change output:
each change is listed in the CHANGELOG under the output-stability rule.

#### WP-X2. Differential XPath harness

- **State:** OPEN (F23, F24 re-verified 2026-12-04)
- **Problem:** the v1 M2 gate ("differential harness green") was never built; XPath fuzzing draws from `const EXPRS` (`fuzz/fuzz_targets/xpath_eval.rs:26`).
- **Change:** a `conformance/xpath-diff` binary that generates expressions from the grammar (bounded depth) over a document corpus and compares oxml with libxml2 (`xmllint --xpath`, run as a subprocess in CI only) or sxd-xpath; a known-differences file with a reason per entry; extend `xpath_eval` fuzzing to generated expressions.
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

- **State:** OPEN (F25, F31; the `translate()` half of F31 is DONE, `xpath/functions.rs:381`)
- **Problem:** `ErrorKind::Io(String)` (`error.rs:102`) loses the source; oxml-cli and oxml-lsp key on message text; `xpath_one` recompiles per call (`xpath/typed.rs:187`).
- **Change:** a stable `code()` on every error kind documented in a reference table; keep the `Io` source behind `std`; a small cache in a `Query` helper (not in `Document`, to keep it `Sync`).
- **Files:** `crates/oxml/src/error.rs`, `xpath/typed.rs`, `doc/USER-GUIDE.md`.
- **Interface:**

```rust
impl Error { pub fn code(&self) -> &'static str; }
```

- **Test first:** a test that every `ErrorKind` variant has a unique, documented code; fails today (no `code()`).
- **Done when:** oxml-cli and oxml-lsp print codes; the reference table is generated and checked in CI.
- **Gate:** `errors.rs` plus the docs drift test.
- **Breaking:** the `ErrorKind::Io` payload type changes (DEPRECATIONS entry).
- **Rollback:** revert; codes are additive, the `Io` change is the only break.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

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

- **State:** OPEN (F28 now READ; F29 partly READ; F30 still CLAIMED)
- **Problem:** ATTLIST defaults discarded (`dtd.rs:192`, `:1076`); external fetch uncached per reference; error offsets on CRLF and decoded input.
- **Change:** re-run the audit probes; for each that reproduces, apply declared defaults (XML 1.0 section 5.1), cache `ExternalSource::fetch` per system id within one parse and charge the budget before normalising, map offsets back to the caller's bytes.
- **Files:** `crates/oxml/src/{parser,dtd,external,error}.rs`.
- **Interface:** possibly `Error::source_offset()`.

```rust
pub fn source_offset(&self) -> Option<usize>;
```

- **Test first:** one test per probe; each must fail on today's `main` before its fix, or the finding is closed as WRONG-PREMISE.
- **Done when:** the probes pass and the W3C ratchet is unchanged or better.
- **Gate:** `W3C conformance`, `external.rs`, `errors.rs`.
- **Breaking:** applying ATTLIST defaults changes the tree for documents with defaults (CHANGELOG and DEPRECATIONS entry).
- **Rollback:** revert per fix.
- **Effort:** M · **Depends on:** WP-X2 · **Owner:** Sebastien Rousseau

#### WP-B1. Absolute throughput

- **State:** BLOCKED (D20; F32 open since 0.0.6)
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

### Milestone M16 (0.0.26): plan v1 milestones M6 and M7

Differentiators wait for D2; the function registry is a free seam and
`graft` needs no decision. Additive.

#### WP-C1. C14N 1.0, 1.1 and Exclusive

- **State:** BLOCKED (D2, D3, D22)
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

- **State:** OPEN (the registry is a free seam; the rest waits on D2)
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

- **State:** BLOCKED (D4; deferred by recommendation)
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

### Milestone M17 (0.0.27 onward): satellite features and site experience

Carried from the six satellite `doc/ROADMAP.md` files, all re-verified
OPEN on 2026-12-04 (READ), and plan v1's site phases 3 and 4. One
satellite per release.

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
- **Problem:** plan v1's homepage order and component list are not fully in place; design direction open (D5).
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

- **State:** PARTIAL (oxml 65 to 22 offenders by plan v1; 22 still on 2026-12-04; xmlschema 40, oxml-json 2, three satellites 1 each, oxml-wasm 0)
- **Problem:** F39, led in oxml by `DtdParser::parse_attlist_decl` (cyclomatic 17) and `parse_doctype` (15).
- **Change:** each release refactors at least the worst offender in oxml and xmlschema below every ceiling, with characterisation tests first, and regenerates the baseline to record the improvement only.
- **Files:** `complexity-baseline.tsv`, the refactored sources.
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
| 0.0.20 | M10 | F1, R2, W5, P2, SC1, SC5, Q1 | No | C6, C10, C2 | next |
| 0.0.21 | M11 | SC2, SC3, SC4, SC6, G2, G3, W0, W6, Q1 | No | C7, C8, C1, P5 | 2026-12 (INFERRED) |
| 0.0.22 | M12 | D2, W1, Q1 | Repository paths only | C2, P4, P6, P7 | 2027-01 (INFERRED) |
| 0.0.23 | M13 | I1, I2, SC7, Q1 | No | C3, C4 | 2027-01 (INFERRED) |
| 0.0.24 | M14 | K1, W2, Q1 | No | C5, P5 | 2027-02 (INFERRED) |
| 0.0.25 | M15 | X2, X3, S2, P1, B1, X12, X13, Q1 | Yes (planned: `ErrorKind::Io`, ATTLIST defaults, X12 output stability) | C9, C11, C6 | 2027-02 (INFERRED) |
| 0.0.26 | M16 | C1, C2, E1, E2, Q1 | No (additive) | C9 | after D2 |
| 0.0.27 onward | M17 | X7 to X11, W3, W4, Q1 | X8, X11 possible | product features, P8 | one satellite per release |

**This week:** push the seven `feat/v0.0.20` branches with WP-F1,
WP-R2, WP-W5 and WP-P2; owner deletes `CARGO_REGISTRY_TOKEN` (WP-SC1);
republish the artifact as plan version 2.

## 12. Risks

| Risk | Likelihood | Impact | Mitigation | Trigger to act |
| --- | --- | --- | --- | --- |
| `SCORECARD_TOKEN` expires 2027-03-03 and Branch-Protection returns to an internal error | High (fixed date) | Low | Renew in February 2027 | Calendar date 2027-02-15, or Branch-Protection -1 on any run |
| Scheduled Security runs go red unnoticed again (18 days in November 2026, plan v1) | Medium | Medium | Treat a red scheduled run as a same-day fix | Any red scheduled run on `main` |
| One maintainer: bus factor 1 | High | High | `AGENTS.md`, `DEVELOPMENT.md` (WP-G2), runnable gates, this plan in the repository | Any gap in releases over 30 days |
| Lockstep releases of 8 members each cost a release in unchanged members | High | Low | Scripted release order (core, then xmlschema, oxml-wasm, oxml-lsp, then oxml-cli, oxml-mcp, then site) | A member left at an older version |
| ClusterFuzzLite finds crashes that block the 0.0.20 release | Medium | Medium | Fix forward on the branch; commit each crashing input as a seed | A red ClusterFuzzLite job |
| The differential harness finds many differences and delays 0.0.25 | Medium | Medium | Known-differences file with reasons; ship the job non-blocking first, then required | More than 20 unexplained differences |
| M6 built without a buyer | Medium | High | D2 gate; only free seams first | Work on C14N starts before D2 |
| Site redesign displaces proof work | Medium | Medium | D5 option B; proof gates before design | Design PRs before WP-W2 is DONE |
| The `doc/` to `docs/` move breaks inbound links | Medium | Low | D16 option B is available; release notes list it | Owner's choice in D16 |
| New packaging channels add maintenance per release | Medium | Medium | D18 limits channels; generated from the release build | A channel lagging a release |
| A stored registry token leaks before deletion | Low | High | WP-SC1 | Any crates.io publish not from `release.yml` |

## 13. Not in this plan

- XSLT, XPath 2.0 or 3.1 (D12; xee exists), and error recovery for malformed documents (`doc/ROADMAP.md`, "Not planned").
- Competing with quick-xml on raw streaming speed.
- Fetching anything over the network or filesystem from the parser: the property that makes XXE impossible.
- Structural editing tools in oxml-mcp (its ROADMAP: it would change the threat model).
- An `ns_map!` macro (D10).
- zh-CN, Japanese or German site translations until a named reviewer exists (2026-10-05 site plan rule).
- Carousels, 3D or WebGL heroes, auto-playing video and chat widgets on the site; copying another brand's typeface, colours or imagery.
- Telemetry or network calls in any crate; monetisation work until D2 is decided.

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
- OpenSSF Scorecard API: <https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/oxml> (read 2026-12-04).
- crates.io API: <https://crates.io/api/v1/crates/oxml> (read 2026-12-04).
- Live site <https://oxmllib.com/> (fetched 2026-12-04); GitHub REST API, `sebastienrousseau/*` repositories (read 2026-12-04).

| Plan version | Date | Change |
| --- | --- | --- |
| 1 | 2026-11-29 | First plan on the standard template, published as the claude.ai artifact; merged the 2026-10-06 audit, the ergonomics premise check and the 2026-10-05 oxmllib.com plan; audit at `1f850d9`, v0.0.13 |
| 2 | 2026-12-04 | Moved to `docs/IMPLEMENTATION-PLAN.md`; re-verified every v1 item at `550e7c9` (`origin/main`) and `feat/v0.0.20`, v0.0.19; merged `doc/ROADMAP.md` and the six satellite roadmaps; scored family-wide. ID mapping from the unmerged draft of this version: decisions D1 to D15 became D2, D16 to D22, D1 and D23 to D28 in that order; findings F1 to F28 became F53 to F68 or merged into F23, F27, F32, F35, F36, F37, F39, F40 and F50; work packages as listed at the top of section 10 |
