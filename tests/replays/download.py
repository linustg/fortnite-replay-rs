#!/usr/bin/env python3
"""Downloads the sample replays from where they were published. They contain names and account ids
of real players, so they are not part of this repository.

Files that are already there and correct are kept.
"""

import hashlib
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ARCHIVE = "EZFNDEV/FortniteReplayArchive/e81a741ccadfc02169d240165f168d84d4d433b6"
READER = "ThisNils/node-replay-reader/ed4ee5111d0b56e456d3a3c876ee1ea849d2c527"
REPLAYS = "phantoimexe/Fortnite-Replays/4d3f57d4645b2435cd1e479ba26c8b24a2bcdc35"

# Name, repository with commit, path, SHA-256
SAMPLES = [
    (
        "3.50",
        ARCHIVE,
        "++Fortnite+Release-3.50/UnsavedReplay-2018.04.20-17.09.14.replay",
        "a2b02f0e499fd6ff811c8e6dfaf4bda2210d9e2e111330675167260acb5f7bc0",
    ),
    (
        "6.01",
        ARCHIVE,
        "++Fortnite+Release-6.01/UnsavedReplay-2018.10.06-22.00.32.replay",
        "8d9fc5565bdd931381f6f32fc49c02ccdad282a694d590363e33cee3d2e8cb0e",
    ),
    (
        "8.11",
        READER,
        "test/replays/client-8.11.replay",
        "5a944aef07733e241bcae982dc4f605f31899d860282bca649e5af430e684416",
    ),
    (
        "9.41",
        ARCHIVE,
        "++Fortnite+Release-9.41/season09-2019.07.25.replay",
        "3a17d854297fb577d330d1b7ed27e5889ef9219ef6f75c7d3e2535652c5c46c1",
    ),
    (
        "16.40",
        ARCHIVE,
        "++Fortnite+Release-16.40/3ce5f46a-4da5-4a4a-9cec-c000a6588276.replay",
        "0541373a885d33bb8a4869c15afdc13c878eae29e10f644b94a61621d3df1fd1",
    ),
    (
        "21.40-server",
        READER,
        "test/replays/server-21.40.replay",
        "a37878bb2129a7362311978340f2356c062f6bf22e6b38ccd11728c86f1833ad",
    ),
    (
        "22.00",
        READER,
        "test/replays/client-22.00.replay",
        "88c20d114e135b4de6a2fa6360c1b7faa928e3432d56a813276aed64239116b3",
    ),
    (
        "43.11-a",
        REPLAYS,
        "bastap.replay",
        "06811d17162dbf8b8e7f74b366757e2a2ab9bad80ad26ec7ce1d56aa3e3eac91",
    ),
    (
        "43.11-b",
        REPLAYS,
        "UnsavedReplay-2026.12.01-23.36.08.replay",
        "6643ba988fb0e35f65ea6159cde00d7e87b520f2b19a42517ef49597062496c9",
    ),
]


def is_correct(data: bytes, sha256: str) -> bool:
    return hashlib.sha256(data).hexdigest() == sha256


def main() -> int:
    folder = Path(__file__).parent
    failed = False
    for name, repository, path, sha256 in SAMPLES:
        target = folder / f"{name}.replay"
        if target.exists() and is_correct(target.read_bytes(), sha256):
            print(f"{target.name}: already there")
            continue
        url = f"https://raw.githubusercontent.com/{repository}/{urllib.parse.quote(path)}"
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                data = response.read()
        except OSError as error:
            print(f"{target.name}: {error} ({url})", file=sys.stderr)
            failed = True
            continue
        if not is_correct(data, sha256):
            print(f"{target.name}: wrong checksum ({url})", file=sys.stderr)
            failed = True
            continue
        target.write_bytes(data)
        print(f"{target.name}: downloaded")
    return failed


if __name__ == "__main__":
    sys.exit(main())
