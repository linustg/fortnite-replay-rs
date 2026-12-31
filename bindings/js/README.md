# fortnite-replay for JavaScript

Reads Fortnite `.replay` files in Node.js and browsers: match info, events, players, positions, kill feed, damage and storm, and every recorded update of the game, such as inventories. Comes with TypeScript definitions. A WebAssembly wrapper for the Rust library [fortnite-replay](https://github.com/linustg/fortnite-replay-rs/blob/main/README.md), which also lists the supported versions and limitations.

[See it in action](https://linustg.github.io/fortnite-replay-rs/): this page reads replays in the browser with this package.

```js
import { readFile } from "node:fs/promises";
import { Replay } from "fortnite-replay";

const replay = await Replay.parse(await readFile("match.replay"));
console.log(replay.header.branch, replay.info.lengthMs, replay.events.length);

const data = replay.matchData();
for (const player of data.players) {
  console.log(player.name, player.kills, player.placement, player.positions.length);
}
```

In a browser, get the data from a file input. The file stays on the device:

```js
const replay = await Replay.parse(await input.files[0].arrayBuffer());
```

## Install

```bash
npm install fortnite-replay
```

In Node.js, it needs version 20.16 or newer. The package is an ES module. Bundlers have to support `new URL("file.wasm", import.meta.url)`. Without one, serve the folder over HTTP and import `index.js`.

## Usage

| Call | Result |
| --- | --- |
| `await Replay.parse(data)` | `info`, `header`, `events` and `isTruncated`. This is fast. Takes an `ArrayBuffer` or `Uint8Array`. |
| `replay.matchData()` | `players`, `killFeed`, `damage`, `safeZones`, `recordedBy`, `stats`, `unreadable`. Decodes everything on every call, so keep the result. |
| `replay.play(...types)` | Iterates over the updates of these types, or over all without arguments. |

The names are the same as in Rust, but in camel case. Some things look different from Rust:

- `event.type` says what `event.data` contains, for example `"Elimination"`. A `PlayerId` has a `type` and a `value`.
- Missing values are `null`.
- Ticks are a `bigint`, because they do not fit into a number. `JSON.stringify` does not accept those.
- `info.timestampUnix`, `header.gameVersion` and `isTruncated` are properties and not methods.
- `Replay::play` takes the types that you want instead of a visitor, see below.

```js
for (const event of replay.events) {
  if (event.type === "Elimination") {
    console.log(event.startMs, event.data.eliminator.id.value, event.data.eliminated.id.value);
  }
}
```

### Everything else in a replay

`play` goes through the match in the order of the recording and returns the updates that the server sent. Pass the types that you need. The rest is skipped in WebAssembly, which is faster. This follows what every inventory contains:

```ts
import { readFile } from "node:fs/promises";
import { Inventory, type InventoryItem, PlayerState, Replay } from "fortnite-replay";

const replay = await Replay.parse(await readFile("match.replay"));
const inventories = new Map<number, Map<number, InventoryItem>>();

for (const update of replay.play(Inventory, PlayerState)) {
  switch (update.kind) {
    case "Inventory": {
      const items = inventories.get(update.actor) ?? new Map<number, InventoryItem>();
      inventories.set(update.actor, items);
      for (const id of update.removedItems ?? []) items.delete(id);
      for (const item of update.items ?? []) {
        items.set(item.id, item);
        if (item.definition) {
          console.log(`${update.time.toFixed(1)}s: ${item.count ?? 1}x ${item.definition.name}`);
        }
      }
      break;
    }
    case "PlayerState":
      if (update.kills !== undefined) {
        console.log(`${update.time.toFixed(1)}s: ${update.actor} has ${update.kills} kills`);
      }
  }
}
```

TypeScript knows that `update` is an `Inventory` or a `PlayerState` here. `kind` tells them apart, and then only the fields of that type are available.

- **An update has only what changed.** All other fields are `undefined`. If the server sent that there is no object, the field is `null`.
- **`update.actor`** is the id of the object in the world. References have the same `id`, so `pawn.playerState.id` leads to the updates of that `PlayerState`. Ids can be used again after an `ActorClosed`.
- **`update.unknown`** has what this library has no field for, as `Uint8Array` under the name from Fortnite.
- **Function calls**, such as `DamageCue`, are updates too and have a `functionName`.

| Types | |
| --- | --- |
| `Inventory`, `PlayerState`, `PlayerPawn`, `Weapon`, `Pickup`, `Container`, `BuildingPiece`, `Vehicle`, `Projectile`, `SupplyDrop`, `BattleBus`, `GameState`, `Storm` | Common objects |
| `DamageCue`, `GameplayCue`, `WeaponReload` | Common function calls |
| `import … from "fortnite-replay/classes"` | About 250 more, with the names from Fortnite |
| `ActorOpened`, `ActorClosed`, `ExternalData` | Objects that appear and disappear, and extra data for them |
| `UnknownObject`, `UnknownCall` | Everything without a type. `className` and `functionName` say what it is. |
| `ObjectUpdate`, `FunctionCall` | All objects, or all calls |

What a replay contains depends on the game version and on who recorded it. Some versions have no items in their inventories, for example.

Only a small part of the updates is in memory at a time, and leaving the loop early stops the work. A `Playback` can only be used once. Its `stats` count what was read so far and what had to be skipped.

Files that cannot be read throw a `ReplayError`. Damage inside of the network stream does not: `matchData` and `play` skip it and count it in `stats`.

`matchData` and `play` block. In a browser, use a worker for large replays.

## Tests

They compare the results with those of the Rust library, for the replays in `tests/replays` and for damaged copies of them. Download those replays first, with `python3 tests/replays/download.py` in the main folder.

Building the package needs [Rust](https://rustup.rs) with the WebAssembly target. The first build also compiles the `wasm-bindgen` tool into `.tools`. In this folder:

```bash
rustup target add wasm32-unknown-unknown
npm install
npm run build
npm test
```

The types of `play` are generated from [schema.toml](https://github.com/linustg/fortnite-replay-rs/blob/main/bindings/play/schema.toml), which also explains how to add fields. After a change, run this in the main folder and build again:

```bash
cargo run --manifest-path bindings/generate/Cargo.toml
```

## License

MIT. This project is not affiliated with or endorsed by Epic Games.
