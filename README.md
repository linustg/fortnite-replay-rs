# fortnite-replay

[![crates.io](https://img.shields.io/crates/v/fortnite-replay)](https://crates.io/crates/fortnite-replay)
[![PyPI](https://img.shields.io/pypi/v/fortnite-replay)](https://pypi.org/project/fortnite-replay/)
[![npm](https://img.shields.io/npm/v/fortnite-replay)](https://www.npmjs.com/package/fortnite-replay)
[![docs.rs](https://img.shields.io/docsrs/fortnite-replay)](https://docs.rs/fortnite-replay)
[![CI](https://github.com/linustg/fortnite-replay-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/linustg/fortnite-replay-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/linustg/fortnite-replay-rs/blob/main/LICENSE)

Read Fortnite `.replay` files in **Rust**, **Python** and **JavaScript**: players, kills, placements, positions, damage, storm, inventories, and everything else that the game recorded.

**[Try it in your browser](https://linustg.github.io/fortnite-replay-rs/)** with one of your replays or an example. The file stays on your device.

- [Quick start](#quick-start)
- [What you get](#what-you-get)
- [Why use it](#why-use-it)
- [Limitations](#limitations)

## Quick start

On Windows, your replays are in `%LOCALAPPDATA%\FortniteGame\Saved\Demos`. All three examples print the same:

```text
#1 PlayerOne: 7 kills
#2 PlayerTwo: 3 kills
```

### Rust

```bash
cargo add fortnite-replay
```

```rust
use fortnite_replay::Replay;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("match.replay")?;
    let data = Replay::parse(&bytes)?.match_data();

    for player in &data.players {
        if let (Some(name), Some(place)) = (&player.name, player.placement) {
            println!("#{place} {name}: {} kills", player.kills);
        }
    }
    Ok(())
}
```

[Rust documentation](https://docs.rs/fortnite-replay)

### Python

```bash
pip install fortnite-replay
```

```python
from fortnite_replay import Replay

data = Replay.open("match.replay").match_data()

for player in data.players:
    if player.name and player.placement:
        print(f"#{player.placement} {player.name}: {player.kills} kills")
```

[Python documentation](bindings/python/README.md)

### JavaScript and TypeScript

```bash
npm install fortnite-replay
```

```js
import { readFile } from "node:fs/promises";
import { Replay } from "fortnite-replay";

const replay = await Replay.parse(await readFile("match.replay"));

for (const player of replay.matchData().players) {
  if (player.name && player.placement) {
    console.log(`#${player.placement} ${player.name}: ${player.kills} kills`);
  }
}
```

It also runs in the browser, where the replay never leaves the device. [JavaScript documentation](bindings/js/README.md)

## What you get

| | Rust | Python | JavaScript |
| --- | --- | --- | --- |
| **Match info and events:** game version, length, eliminations, match and team stats, storm circles | `Replay::parse` | `Replay.open` | `Replay.parse` |
| **The match:** players (name, id, platform, team, placement, kills, skin), their positions, kill feed, damage, storm | `match_data` | `match_data` | `matchData` |
| **Everything else:** inventories, weapons, vehicles, pickups, buildings and every other update that the server sent | `play`, `into_playback` | `play` | `play` |

In Python and TypeScript, `play` has types for about 270 kinds of updates. Ask for the ones you need, and your editor knows their fields. This prints every item that shows up in an inventory:

```python
from fortnite_replay import Inventory, Replay

for update in Replay.open("match.replay").play(Inventory):
    for item in update.items or []:
        if item.definition:
            print(f"{update.time:.0f}s: {item.count or 1}x {item.definition.name}")
```

In Rust, `play` calls your own `Visitor` for every property, and `into_playback` does it one step at a time. The network data names its fields but not their types. This lists them, so that you can read them with the matching `BitReader` method. It runs in a copy of this repository:

```bash
cargo run --release --example fields -- match.replay PlayerPawn
```

The `serde` feature serialises the results.

## Why use it

- **Old and new replays.** Tested with 36 replays from 34 game versions between 3.5 and 43.11. Other versions in that range should work, and newer ones have a good chance, because unknown data is skipped.
- **Fast.** A 75 MB recording of a full match, with 100 players and 470,000 positions, takes 1.7 seconds on an Apple M4, measured from Python.
- **The same results in every language.** The Python and JavaScript packages contain the Rust library, and the tests compare their results with it.
- **Checked results.** A replay stores some facts twice. The tests compare eliminations, storm circles and positions from the network stream with the separately stored events.
- **Made for damaged files.** Broken parts are skipped, and `stats` tells how much could not be read. The tests also run on damaged replays.
- **Easy to install.** The Python package is ready-made for Linux, macOS and Windows, and the JavaScript package is WebAssembly. Neither needs a compiler there.

## Limitations

- A replay contains only what the server sent to the recording player. Distant players have few or no positions.
- Some server recordings contain events but no network stream, so there are no players in `match_data`.
- `kill_feed` can contain a few entries without a cause at the very start of a match.
- Checkpoints are not decoded. They repeat the state for fast-forwarding and add no information.
- The `sessionG0` and `AdditionGFPEventGroup` events are not understood and returned as raw bytes.

## More

- [FORMAT.md](FORMAT.md) describes the file format.
- [CONTRIBUTING.md](CONTRIBUTING.md) explains how to build and test, and what to do when a new game version changes something.
- A replay does not work? [Open an issue](https://github.com/linustg/fortnite-replay-rs/issues/new/choose).

MIT License, with credits in [NOTICE.md](NOTICE.md). This project is not affiliated with or endorsed by Epic Games. Fortnite is a trademark of Epic Games, Inc.
