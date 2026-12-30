"""Tests ``Replay.play``. The updates are compared with what the shared Rust code returns."""

import dataclasses
import json
import os
import subprocess
import sys
import threading
from pathlib import Path

import pytest

import fortnite_replay
from fortnite_replay import (
    ActorOpened,
    ArrayItem,
    ExternalData,
    FunctionCall,
    GameplayCue,
    Inventory,
    ObjectRef,
    ObjectUpdate,
    PlayerPawn,
    PlayerState,
    Replay,
    ReplayError,
    UnknownCall,
    UnknownObject,
    Update,
    Weapon,
    classes,
)
from test_replays import ROOT, SAMPLES, damaged_files

DUMP = ["cargo", "run", "--release", "--quiet", "--manifest-path", ROOT / "bindings/dump/Cargo.toml", "--", "--play"]


def sample(name):
    return Replay.open(ROOT / f"tests/replays/{name}.replay")


def plain(value):
    """Brings a value into the shape of the JSON from Rust."""
    if isinstance(value, ObjectRef):
        return {"id": value.id, "name": value.name}
    if isinstance(value, ArrayItem):
        fields = {name: plain(v) for name, v in vars(value).items()}
        return [fields.pop("id"), fields, fields.pop("unknown")]
    if dataclasses.is_dataclass(value):
        return {f.name: plain(getattr(value, f.name)) for f in dataclasses.fields(value)}
    if isinstance(value, dict):
        return {k: plain(v) for k, v in value.items()}
    if isinstance(value, (list, bytes)):
        return [plain(v) for v in value]
    if isinstance(value, float) and value - value != 0:
        return None  # JSON has no NaN or infinity
    return value


def as_rust(update):
    fields = {name: plain(value) for name, value in vars(update).items()}
    common = [fields.pop(name, None) for name in ("time", "actor", "class_name", "function_name")]
    return [type(update).__name__, *common, fields, fields.pop("unknown", {})]


def compare_with_rust(files):
    """Compares line by line, because there are hundreds of megabytes."""
    count = failed_chunks = 0
    with subprocess.Popen([*DUMP, *files], stdout=subprocess.PIPE, encoding="utf-8") as process:
        lines = map(json.loads, process.stdout)
        for path in files:
            try:
                playback = Replay.open(path).play()
            except ReplayError as error:
                assert next(lines) == {"error": str(error)}, path.name
                continue
            for update in playback:
                expected, actual = next(lines), as_rust(update)
                assert actual == expected, path.name
                count += 1
            stats = dataclasses.asdict(playback.stats)
            assert next(lines) == {"stats": stats}, path.name
            failed_chunks += stats["failed_chunks"]
        assert next(lines, None) is None
    assert process.returncode == 0
    return count, failed_chunks


def test_samples_match_rust():
    count, failed_chunks = compare_with_rust(SAMPLES)
    assert count > 500_000
    assert failed_chunks == 0


def test_damaged_files_match_rust(tmp_path):
    _, failed_chunks = compare_with_rust(damaged_files(tmp_path))
    assert failed_chunks, "nothing was damaged enough to test this"


def test_generated_files_are_up_to_date():
    manifest = ROOT / "bindings/generate/Cargo.toml"
    command = ["cargo", "run", "--quiet", "--manifest-path", manifest, "--", "--check"]
    result = subprocess.run(command, capture_output=True, encoding="utf-8")
    assert result.returncode == 0, result.stderr


def test_filters():
    replay = sample("22.00")
    everything = list(replay.play())
    assert everything == list(replay.play(Update))
    for wanted in [(Inventory,), (PlayerState, Weapon), (ObjectUpdate,), (FunctionCall,), (classes.FortHealthSet,)]:
        updates = list(replay.play(*wanted))
        assert updates, wanted
        assert updates == [u for u in everything if isinstance(u, wanted)]


def test_wrong_types():
    replay = sample("22.00")
    for wrong in ["Inventory", None, int, object, fortnite_replay.Vector, ArrayItem, type("Mine", (Inventory,), {})]:
        with pytest.raises(TypeError, match="expected types such as"):
            replay.play(Inventory, wrong)
    with pytest.raises(TypeError):
        fortnite_replay.Playback()


def test_reads_only_as_far_as_needed():
    replay = sample("22.00")
    playback = replay.play(PlayerPawn)
    first = next(playback)
    frames = playback.stats.frames
    assert 0 < frames < 100
    assert playback.stats.frames == frames, "reads on without being asked"
    # A new one starts from the beginning.
    assert next(replay.play(PlayerPawn)) == first
    for _ in playback:
        pass
    assert playback.stats == replay.match_data().stats
    assert next(playback, None) is None


def test_exceptions_in_the_loop_get_out():
    class Mine(Exception):
        pass

    playback = sample("22.00").play(PlayerState)
    with pytest.raises(Mine):
        for _ in playback:
            raise Mine
    assert next(playback), "the playback can still be used"


def test_not_sent_is_different_from_nothing():
    pawns = list(sample("22.00").play(PlayerPawn))
    not_sent = [p for p in pawns if p.current_weapon is None]
    nothing = [p for p in pawns if p.current_weapon is not None and not p.current_weapon]
    weapon = [p for p in pawns if p.current_weapon]
    assert not_sent and nothing and weapon
    assert all("current_weapon" not in vars(p) for p in not_sent)
    assert all(p.current_weapon == ObjectRef(0, None) for p in nothing)


def test_unknown_things_are_available():
    replay = sample("43.11-a")
    unknown = list(replay.play(UnknownObject, UnknownCall))
    assert any(isinstance(u, UnknownObject) and u.unknown and u.class_name.startswith("/") for u in unknown)
    assert any(isinstance(u, UnknownCall) and u.function_name for u in unknown)
    assert all(type(value) is bytes for u in unknown for value in u.unknown.values())
    assert next(sample("6.01").play(ExternalData)).data


def test_inventory():
    """Follows what the inventories contain, as in the README."""
    inventories, names = {}, set()
    for update in sample("9.41").play(Inventory):
        items = inventories.setdefault(update.actor, {})
        for item in update.items or []:
            items[item.id] = item
            names.add(item.definition.name if item.definition else None)
        for id in update.removed_items or []:
            del items[id]
    assert "WoodItemData" in names
    assert any(items for items in inventories.values())


def test_actors_connect_the_updates():
    replay = sample("22.00")
    players = {p.account_id for p in replay.match_data().players if p.account_id}
    opened, states, pawns = {}, {}, set()
    for update in replay.play(ActorOpened, PlayerState, PlayerPawn):
        match update:
            case ActorOpened():
                opened[update.actor] = update
            case PlayerState(unique_id=str(id)) if id:
                states[update.actor] = id
            case PlayerPawn(player_state=ObjectRef(id=id)) if id:
                pawns.add(id)
    assert players and players <= set(states.values())
    assert pawns & states.keys()
    assert all(opened[actor].class_name == "/Script/FortniteGame.FortPlayerStateAthena" for actor in states)


def test_updates_are_normal_objects():
    update = next(u for u in sample("22.00").play(GameplayCue))
    assert repr(update).startswith("GameplayCue(time=")
    assert "NetMulticast_InvokeGameplayCue" in update.function_name
    assert update == update
    assert update != "something else"
    update.unknown.clear()
    assert update.unknown == {}


def test_threads():
    replay = sample("9.41")
    expected = list(replay.play(Weapon))
    results = [None] * 4

    def work(i):
        results[i] = list(replay.play(Weapon))

    threads = [threading.Thread(target=work, args=(i,)) for i in range(len(results))]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert all(result == expected for result in results)


def test_pyright():
    """The file has mistakes on purpose. Pyright has to find exactly those."""
    pytest.importorskip("pyright")
    # Pyright gets installed on first use. This keeps it inside of the environment.
    env = {**os.environ, "PYRIGHT_PYTHON_CACHE_DIR": str(Path(sys.prefix) / "pyright")}
    folder = Path(__file__).parent / "typing"
    command = [sys.executable, "-m", "pyright", "--pythonpath", sys.executable, "--project", folder]
    result = subprocess.run(command, capture_output=True, encoding="utf-8", env=env)
    assert result.returncode == 0, result.stdout + result.stderr
