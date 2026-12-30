"""Compares the results with what the Rust library itself reads from the same files.

Needs cargo, for the program in ``bindings/dump`` that prints the Rust results.
"""

import dataclasses
import json
import random
import subprocess
from pathlib import Path

import pytest

import fortnite_replay
from fortnite_replay import Replay, ReplayError

ROOT = Path(__file__).parents[3]
SAMPLES = sorted((ROOT / "tests/replays").glob("*.replay"))
assert SAMPLES, "the sample replays are missing, run tests/replays/download.py"


def rust_results(paths):
    command = ["cargo", "run", "--release", "--quiet", "--manifest-path", ROOT / "bindings/dump/Cargo.toml", "--"]
    output = subprocess.run([*command, *paths], check=True, capture_output=True, encoding="utf-8").stdout
    return [json.loads(line) for line in output.split("\n") if line]


def as_rust(value):
    """Brings a result into the shape of the JSON from Rust."""
    if isinstance(value, fortnite_replay.Event):
        fields = {f.name: as_rust(getattr(value, f.name)) for f in dataclasses.fields(value)}
        kind = fields.pop("type")
        return {**fields, "data": {kind: {"ticks": value.data} if kind == "Timecode" else fields["data"]}}
    if isinstance(value, fortnite_replay.PlayerId):
        return "Bot" if value.type == "Bot" else {value.type: value.value}
    if dataclasses.is_dataclass(value):
        return {f.name: as_rust(getattr(value, f.name)) for f in dataclasses.fields(value)}
    if isinstance(value, (list, tuple, bytes)):
        return [as_rust(v) for v in value]
    if isinstance(value, float) and value - value != 0:
        return None  # JSON has no NaN or infinity
    return value


def python_result(data):
    try:
        replay = Replay(data)
    except ReplayError as error:
        return {"error": str(error)}
    result = {name: as_rust(getattr(replay, name)) for name in ("info", "header", "events", "is_truncated")}
    result["timestamp_unix"] = result["info"].pop("timestamp_unix")
    result["game_version"] = result["header"].pop("game_version")
    result["match_data"] = as_rust(replay.match_data())
    return result


def assert_same(name, python, rust):
    # Comparing the parts one by one keeps pytest from printing megabytes.
    assert python.keys() == rust.keys(), name
    for key in rust:
        if key == "match_data":
            assert python[key].keys() == rust[key].keys(), name
            different = [k for k in rust[key] if python[key][k] != rust[key][k]]
            assert not different, name
        else:
            same = python[key] == rust[key]
            assert same, f"{name}: {key}"


def test_samples_match_rust():
    for path, rust in zip(SAMPLES, rust_results(SAMPLES), strict=True):
        assert "error" not in rust, path.name
        assert_same(path.name, python_result(path.read_bytes()), rust)


def damaged_files(folder):
    """Creates copies of the samples with random damage."""
    rng = random.Random(1)
    files = []
    for path in SAMPLES:
        for round in range(8):
            data = bytearray(path.read_bytes())
            # The first rounds only hit the header, where the lengths and versions are.
            end = 2000 if round < 3 else len(data)
            for _ in range([1, 3, 10, 100][round % 4]):
                data[rng.randrange(end)] = rng.randrange(256)
            del data[len(data) - rng.randrange(len(data) // 4) :]
            files.append(folder / f"{path.stem}-{round}.replay")
            files[-1].write_bytes(data)
    return files


def test_damaged_files_match_rust(tmp_path):
    files = damaged_files(tmp_path)
    failed_chunks = 0
    for path, rust in zip(files, rust_results(files), strict=True):
        assert_same(path.name, python_result(path.read_bytes()), rust)
        failed_chunks += rust.get("match_data", {}).get("stats", {}).get("failed_chunks", 0)
    assert failed_chunks, "nothing was damaged enough to test this"


@pytest.mark.parametrize("data", [b"", b"x", b"not a replay" * 100])
def test_errors_are_normal_exceptions(data):
    with pytest.raises(ReplayError) as error:
        Replay(data)
    assert isinstance(error.value, ValueError)
    assert str(error.value)


def test_inputs():
    path = SAMPLES[0]
    data = path.read_bytes()
    expected = Replay(data).info
    assert Replay.open(path).info == Replay.open(str(path)).info == expected
    assert Replay(memoryview(data)).info == expected
    # The data is copied, so changing it later must not matter.
    buffer = bytearray(data)
    replay = Replay(buffer)
    buffer[:] = bytes(len(buffer))
    assert replay.match_data() == Replay(data).match_data()
    with pytest.raises(TypeError):
        Replay("match.replay")
    with pytest.raises(FileNotFoundError):
        Replay.open("does not exist")
