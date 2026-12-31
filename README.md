# fortnite-replay

A Rust library for reading Fortnite `.replay` files: match info, events, and the full recorded network stream with players, positions, kill feed, damage and storm.

```rust
let bytes = std::fs::read("match.replay")?;
let replay = fortnite_replay::Replay::parse(&bytes)?;
let data = replay.match_data();

for player in &data.players {
    println!("{:?}: {} kills, place {:?}", player.name, player.kills, player.placement);
}
```

Try it on a replay, in a copy of this repository (on Windows they are in `%LOCALAPPDATA%\FortniteGame\Saved\Demos`):

```bash
cargo run --release --example summary -- match.replay
```

## Install

```bash
cargo add fortnite-replay
```

There are also packages for [Python](bindings/python/README.md) (`pip install fortnite-replay`) and [JavaScript](bindings/js/README.md) (`npm install fortnite-replay`).

## What you get

| Call | Result |
| --- | --- |
| `Replay::parse` | Header, game version, and events: eliminations, match and team stats, storm circles, position samples |
| `Replay::match_data` | Players (name, id, platform, team, placement, kills, skin), their positions, kill feed, damage, storm |
| `Replay::play` | Every replicated property and function call, through your own `Visitor` |
| `Replay::into_playback` | The same as `play`, but one step at a time, so you can pause or stop |

The network data names its fields but not their types. For anything `match_data` does not cover, list the available fields, then read them in a `Visitor` with the matching `BitReader` method:

```bash
cargo run --release --example fields -- match.replay PlayerPawn
```

Enable the `serde` feature to serialise the results.

## Supported versions

Tested with 36 replays from 34 game versions between 3.5 and 43.11. Other versions in that range should work, and newer ones have a good chance, because unknown data is skipped. `MatchData::stats` tells how much could not be read.

## Limitations

- A replay contains only what the server sent to the recording player. Distant players have few or no positions.
- Some server recordings contain events but no network stream, so `match_data` is empty for them.
- `kill_feed` can contain a few entries without a cause at the very start of a match.
- Checkpoints are not decoded. They repeat the state for fast-forwarding and add no information.
- The `sessionG0` and `AdditionGFPEventGroup` events are not understood and returned as raw bytes.
- Inventories, vehicles, health and cosmetics besides the skin are only available through `play`. The wrappers for [Python](bindings/python/README.md) and [JavaScript](bindings/js/README.md) have types for them.

## Tests

`cargo test` runs on sample replays that you have to download once, with `python3 tests/replays/download.py`. The tests compare the network stream with the separately stored events: eliminations, storm circles and positions have to agree.

To find out whether a new game version changed the format, point the tests to a folder with replays from it. They fail and say what is new, changed or missing. See [tests/replays/README.md](tests/replays/README.md).

```bash
FORTNITE_REPLAYS=/path/to/replays cargo test
```

At runtime, `MatchData::unreadable` lists fields that did not have the expected type.

The file format is described in [FORMAT.md](FORMAT.md). See [NOTICE.md](NOTICE.md) for the projects this builds on.
