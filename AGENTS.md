<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# AGENTS.md

Invariants for changes to `oxml`, by people or by automated agents.
They are addressed to agents because an agent can change many files
before anyone looks.

## 1. Core invariants

1. **The document is hostile; the caller is not.** Every resource a
   document can make the parser spend has a limit in `Limits`, and a
   new code path that spends one must charge it. The threat model is
   [docs/SECURITY-MODEL.md](docs/SECURITY-MODEL.md).
2. **No unsafe code.** The crate is `#![forbid(unsafe_code)]`.
3. **`no_std` stays `no_std`.** The core builds with `alloc` only;
   `std` items sit behind the `std` feature.
4. **No recursion on input-controlled depth.** Deep input must fail
   with a limit error, never overflow the stack. A walk over the tree,
   a DTD or an entity chain is iterative.
5. **Conformance only ratchets.** The W3C suite baseline in
   `conformance/baselines/` may gain passes, never lose them.
6. **Versions move in `0.0.1` steps**, only on the release branch
   `feat/v<next>`, and the family (oxml-cli, oxml-wasm, oxml-mcp,
   oxml-lsp, xmlschema, oxml-json) ships at the same version.
7. **Dual licence.** Apache-2.0 OR MIT; every source file carries an
   SPDX header (`scripts/check-spdx.py`).

## 2. Before you say it is done

```console
bash scripts/gate.sh
```

It must end with `all green`. A fix for a bug comes with a test that
failed before the fix; a fuzz finding comes with its input in
`fuzz/seeds/<target>/`. Function complexity stays under the ceilings
(cyclomatic 10, cognitive 15, Halstead difficulty 30, 60 lines), and a
function already listed in `complexity-baseline.tsv` may not get worse.

## 3. Things that look like bugs and are not

- **An external entity expands to nothing.** The parser never opens a
  file or a socket; external text comes only from an `ExternalSource`
  the caller supplies.
- **`XPath::evaluate` is unbounded.** It is infallible, so it cannot
  report a limit. `evaluate_with` and `Document::xpath_one` are
  bounded by default.
- **`count('x')` is `0` under `evaluate`.** XPath 1.0 has no
  exceptions; the fallible entry points report the type error.
- **The streaming reader forgets interned names.** Past 4,096 names it
  empties its tables between events, which keeps memory bounded.
