"""Prints what CHANGELOG.md says about a version such as `0.1.0`, with links to its packages.

Fails if the version is missing there or has no text.
"""

import re
import sys
from pathlib import Path

version = sys.argv[1].removeprefix("v")
changelog = (Path(__file__).parent.parent / "CHANGELOG.md").read_text(encoding="utf-8")
section = re.search(rf"^## {re.escape(version)} \(\d{{4}}-\d\d-\d\d\)\n(.*?)(?=^## |\Z)", changelog, re.MULTILINE | re.DOTALL)
if not section or not section[1].strip():
    sys.exit(f"CHANGELOG.md has no text under a heading like: ## {version} (2026-12-31)")
print(f"""{section[1].strip()}

**Packages:** [crates.io](https://crates.io/crates/fortnite-replay/{version}) · \
[PyPI](https://pypi.org/project/fortnite-replay/{version}/) · \
[npm](https://www.npmjs.com/package/fortnite-replay/v/{version})""")
