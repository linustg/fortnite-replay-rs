# fortnite-replay for Python

Reads Fortnite `.replay` files: match info, events, players, positions, kill feed, damage and storm, and every recorded update of the game, such as inventories. A wrapper for the Rust library [fortnite-replay](https://github.com/linustg/fortnite-replay-rs/blob/main/README.md), which also lists the supported versions and limitations.

[Try it in your browser](https://linustg.github.io/fortnite-replay-rs/), without installing anything.

```python
from fortnite_replay import Replay

replay = Replay.open("match.replay")  # or Replay(data) with bytes
print(replay.header.branch, replay.info.length_ms, len(replay.events))

data = replay.match_data()
for player in data.players:
    print(player.name, player.kills, player.placement, len(player.positions))
```

## Install

```bash
pip install fortnite-replay
```

It needs Python 3.10 or newer. On Linux and macOS (x86-64 and ARM) and on 64-bit Windows, nothing has to be compiled. Elsewhere, pip builds it, which needs [Rust](https://rustup.rs).

## Usage

| Call | Result |
| --- | --- |
| `Replay.open(path)`, `Replay(data)` | `info`, `header`, `events` and `is_truncated`. This is fast. |
| `replay.match_data()` | `players`, `kill_feed`, `damage`, `safe_zones`, `recorded_by`, `stats`, `unreadable`. Decodes everything on every call, so keep the result. |
| `replay.play(*types)` | Iterates over the updates of these types, or over all without arguments. |

The names are the same as in Rust. All results are dataclasses with type hints, so `dataclasses.asdict` works on them. Some things look different from Rust:

- `event.type` says what `event.data` contains, for example `"Elimination"`. A `PlayerId` has a `type` and a `value`.
- `info.timestamp_unix`, `header.game_version` and `is_truncated` are attributes and not methods.
- `Replay::play` takes the types that you want instead of a visitor, see below.

```python
for event in replay.events:
    if event.type == "Elimination":
        print(event.start_ms, event.data.eliminator.id.value, event.data.eliminated.id.value)
```

### Everything else in a replay

`play` goes through the match in the order of the recording and returns the updates that the server sent. Pass the types that you need. The rest is skipped in Rust, which is faster. This follows what every inventory contains:

```python
from fortnite_replay import Inventory, PlayerState, Replay

replay = Replay.open("match.replay")
inventories = {}

for update in replay.play(Inventory, PlayerState):
    match update:
        case Inventory():
            items = inventories.setdefault(update.actor, {})
            for id in update.removed_items or []:
                items.pop(id, None)
            for item in update.items or []:
                items[item.id] = item
                if item.definition:
                    print(f"{update.time:.1f}s: {item.count or 1}x {item.definition.name}")
        case PlayerState(kills=int(kills)):
            print(f"{update.time:.1f}s: {update.actor} has {kills} kills")
```

Type checkers know that `update` is an `Inventory` or a `PlayerState` here, and which fields they have.

- **An update has only what changed.** All other fields are `None`. If the server sent that there is no object, the field is an `ObjectRef` that is false, and not `None`. `vars(update)` has only the fields that were sent.
- **`update.actor`** is the id of the object in the world. An `ObjectRef` has the same id, so `pawn.player_state.id` leads to the updates of that `PlayerState`. Ids can be used again after an `ActorClosed`.
- **`update.unknown`** has what this library has no field for, as `bytes` under the name from Fortnite.
- **Function calls**, such as `DamageCue`, are updates too and have a `function_name`.

| Types | |
| --- | --- |
| `Inventory`, `PlayerState`, `PlayerPawn`, `Weapon`, `Pickup`, `Container`, `BuildingPiece`, `Vehicle`, `Projectile`, `SupplyDrop`, `BattleBus`, `GameState`, `Storm` | Common objects |
| `DamageCue`, `GameplayCue`, `WeaponReload` | Common function calls |
| `fortnite_replay.classes` | About 250 more, with the names from Fortnite |
| `ActorOpened`, `ActorClosed`, `ExternalData` | Objects that appear and disappear, and extra data for them |
| `UnknownObject`, `UnknownCall` | Everything without a type. `class_name` and `function_name` say what it is. |
| `ObjectUpdate`, `FunctionCall`, `Update` | All objects, all calls, or everything |

What a replay contains depends on the game version and on who recorded it. Some versions have no items in their inventories, for example.

Only a small part of the updates is in memory at a time, and leaving the loop early stops the work. `replay.play(...)` returns a `Playback`. Its `stats` count what was read so far and what had to be skipped.

Files that cannot be read raise `ReplayError`, which is a `ValueError`. Damage inside of the network stream does not: `match_data` and `play` skip it and count it in `stats`.

Other Python threads can run while a replay is parsed.

## Tests

They compare the results with those of the Rust library, for the replays in `tests/replays` and for damaged copies of them. Download those replays first, with `python3 tests/replays/download.py` in the main folder.

Building the package needs [Rust](https://rustup.rs). In this folder:

```bash
python -m venv .venv && source .venv/bin/activate
pip install maturin pytest pyright
maturin develop --release
pytest
```

If maturin complains about `CONDA_PREFIX`, run `conda deactivate` or `unset CONDA_PREFIX` first.

The types of `play` are generated from [schema.toml](https://github.com/linustg/fortnite-replay-rs/blob/main/bindings/play/schema.toml), which also explains how to add fields. After a change, run this in the main folder and build again:

```bash
cargo run --manifest-path bindings/generate/Cargo.toml
```

## License

MIT. This project is not affiliated with or endorsed by Epic Games.
