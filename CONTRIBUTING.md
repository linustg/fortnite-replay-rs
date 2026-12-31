# Contributing

Bug reports and pull requests are welcome. For larger changes, open an issue first.

## Replays contain personal data

A replay has the names and account ids of all players in the match. Do not commit replays, and do not post their contents in issues without removing those. `*.replay` is in `.gitignore`.

## Build and test

You need [Rust](https://rustup.rs) and Python 3. Download the sample replays once, then run the tests:

```bash
python3 tests/replays/download.py
cargo test
```

| Folder | Content |
| --- | --- |
| `src` | The Rust library |
| `bindings/play` | The typed updates for `play`. `schema.toml` describes them, and the types of the wrappers are generated from it. |
| `bindings/python`, `bindings/js` | The wrappers. Their READMEs explain how to build and test them. |

CI also checks this:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## A new game version

Newer replays often work without changes. To check, follow [these steps](tests/replays/README.md#checking-a-new-game-version). The tests say which fields are new, changed or missing.
