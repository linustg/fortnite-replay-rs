"""Checks that all packages have the same version, and prints it.

With an argument such as `v0.1.0`, it also has to be that version.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent


def from_toml(path: str) -> str:
    return re.search(r'^version = "(.+)"$', (ROOT / path).read_text(encoding="utf-8"), re.MULTILINE)[1]


def from_json(path: str) -> str:
    return json.loads((ROOT / path).read_text(encoding="utf-8"))["version"]


versions = {
    "Cargo.toml": from_toml("Cargo.toml"),
    "bindings/python/pyproject.toml": from_toml("bindings/python/pyproject.toml"),
    "bindings/js/package.json": from_json("bindings/js/package.json"),
    "bindings/js/package-lock.json": from_json("bindings/js/package-lock.json"),
}
if len(sys.argv) > 1:
    versions["tag"] = sys.argv[1].removeprefix("v")
if len(set(versions.values())) != 1:
    sys.exit("\n".join(["The versions differ:", *(f"  {path}: {version}" for path, version in versions.items())]))
print(versions["Cargo.toml"])
