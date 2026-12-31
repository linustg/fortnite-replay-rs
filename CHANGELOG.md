# Changelog

The Rust, Python and JavaScript packages always have the same version.

## 0.1.1 (2026-12-31)

- The pages on PyPI and npm show how to install the packages.
- The READMEs show how to use the library in Rust, Python and JavaScript, and link to a [demo](https://linustg.github.io/fortnite-replay-rs/).
- The packages have better descriptions and keywords.

No changes to the library itself.

## 0.1.0 (2026-12-31)

The first release, for Rust, Python and JavaScript.

- Reads the header and events of `.replay` files: game version, eliminations, match and team stats, storm circles.
- `match_data` returns the players with placement, kills, team and positions, and the kill feed, damage and storm.
- `play` goes through everything else that was recorded, such as inventories, weapons, vehicles and buildings. Python and TypeScript have types for it.
- Tested with replays from 34 game versions between 3.5 and 43.11.
- Skips damaged parts of a replay, and tells how much could not be read.
- Python 3.10 or newer, ready-made for Linux, macOS and Windows. JavaScript runs in Node.js 20.16 or newer and in browsers.
