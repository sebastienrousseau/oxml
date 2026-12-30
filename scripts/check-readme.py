#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Fail if README.md drifts from the portfolio README template.

The template is the single source of truth for a primary README's
layout (~/Code/AGENTS.md section 7). This reads the template itself,
rather than a copy of its headings kept here, and checks three things:

  * the level-2 headings are exactly the template's, in its order,
    with {{PROJECT_NAME}} filled in;
  * no {{UPPER_SNAKE_CASE}} placeholder is left outside code;
  * the header block is present: the SPDX line, the centered project
    <h1>, and the centered paragraphs around it.

Badges are not compared one by one, except the template's public
`ossf-scorecard` badge. From 0.0.18 the Scorecard workflow publishes
its results, so the badge shows a real score;
`test-scorecard-policy.py` holds the workflow to the rules that
publishing depends on.

Usage: check-readme.py [TEMPLATE]. CI checks the template out of the
standards repository at a pinned commit and passes its path; locally
the default is ~/Code/README-TEMPLATE.md.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_TEMPLATE = pathlib.Path.home() / "Code" / "README-TEMPLATE.md"
FENCED = re.compile(r"^```.*?^```", re.M | re.S)
INLINE = re.compile(r"`[^`\n]*`")
TOKEN = re.compile(r"\{\{[A-Z0-9_]+\}\}")
H1 = re.compile(r'<h1 align="center">([^<]+)</h1>')
H2 = re.compile(r"(?m)^## ([^\n]+)$")
HEADER = ("<!-- SPDX-License-Identifier:", '<p align="center">', '<h1 align="center">')


def prose(text: str) -> str:
    """The text with fenced and inline code removed."""
    return INLINE.sub("", FENCED.sub("", text))


def problems(readme: str, template: str) -> list[str]:
    found = H1.search(readme)
    if not found:
        return ["no centered <h1> naming the project"]
    project = found.group(1).strip()
    want = [h.replace("{{PROJECT_NAME}}", project) for h in H2.findall(prose(template))]
    have = H2.findall(prose(readme))
    out = []
    if have != want:
        out += [f"missing heading: {h}" for h in want if h not in have]
        out += [f"unexpected heading: {h}" for h in have if h not in want]
        if not out:
            out.append("headings are out of the template's order")
    out += [f"unresolved placeholder: {t}" for t in sorted(set(TOKEN.findall(prose(readme))))]
    out += [f"missing header element: {m}" for m in HEADER if m not in readme]
    badge = f"img.shields.io/ossf-scorecard/github.com/sebastienrousseau/{project}?style=for-the-badge"
    if badge not in readme:
        out.append("missing the template's OpenSSF Scorecard badge")
    return out


def main(argv: list[str]) -> int:
    template = pathlib.Path(argv[0]) if argv else DEFAULT_TEMPLATE
    if not template.is_file():
        print(f"template not found: {template}")
        return 2
    found = problems((ROOT / "README.md").read_text(), template.read_text())
    for line in found:
        print("::error file=README.md::" + line)
    if found:
        return 1
    print("README.md follows the template")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
