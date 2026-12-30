#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Run the README's Install and Quick Start as a reader would.

Install: every version it names is the one in the crate's Cargo.toml,
and each `[dependencies]` block resolves and builds in a new project.
The checkout stands in for crates.io, so the check also holds on a
branch whose version is not published yet.

Quick Start: every Rust block runs in those projects. A block that uses
XPath is left out of a project whose dependency turns the default
features off, since XPath is one of them.
"""

import json
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates" / "oxml"
VERSION = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
BLOCK = re.compile(r"^```(\w+)\n(.*?)^```$", re.M | re.S)


def section(title):
    """The (language, text) blocks under `## title`."""
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    body = readme.split(f"\n## {title}\n", 1)[1].split("\n## ", 1)[0]
    return BLOCK.findall(body)


def project(dependencies, blocks, folder):
    """Build and run a new project that depends on oxml as the README says."""
    (folder / "src").mkdir(parents=True)
    (folder / "Cargo.toml").write_text(
        '[package]\nname = "reader"\nversion = "0.0.0"\nedition = "2024"\n\n'
        f"{dependencies}\n[patch.crates-io]\noxml = {{ path = {json.dumps(str(CRATE))} }}\n[workspace]\n",
        encoding="utf-8",
    )
    # Each block is a scope of its own, as its reader meets it.
    body = "\n".join(f"{{\n{block}\n}}" for block in blocks)
    (folder / "src" / "main.rs").write_text(f"fn main() {{\n{body}\n}}\n", encoding="utf-8")
    done = subprocess.run(["cargo", "run", "--quiet"], cwd=folder, text=True, capture_output=True)
    if done.returncode:
        sys.exit(f"{dependencies}\n{done.stdout}{done.stderr}")
    print(f"ok  {dependencies.splitlines()[-1]}: {len(blocks)} Quick Start block(s) run")


def main():
    """Entry point."""
    install = section("Install")
    stated = set(re.findall(r"\b0\.0\.\d+\b", "".join(text for _, text in install)))
    if stated != {VERSION}:
        sys.exit(f"Install names {sorted(stated)}; the crate is {VERSION}")
    rust = [text for language, text in section("Quick Start") if language == "rust"]
    tables = [text for language, text in install if language == "toml"]
    if not rust or not tables:
        sys.exit("the README has no Rust in Quick Start or no [dependencies] in Install")
    with tempfile.TemporaryDirectory() as work:
        for number, table in enumerate(tables):
            bare = "default-features = false" in table
            blocks = [block for block in rust if not (bare and "XPath" in block)]
            project(table, blocks, Path(work, str(number)))


if __name__ == "__main__":
    main()
