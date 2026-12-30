# Sample replays

A small selection across the versions, used by the tests. The names are the game versions. The files contain names and account ids of the players in those matches, so they are not part of this repository. Download them once:

```bash
python3 tests/replays/download.py
```

| File | Source |
| --- | --- |
| `3.50`, `6.01`, `9.41`, `16.40` | [EZFNDEV/FortniteReplayArchive](https://github.com/EZFNDEV/FortniteReplayArchive) |
| `8.11`, `21.40-server`, `22.00` | [ThisNils/node-replay-reader](https://github.com/ThisNils/node-replay-reader) |
| `43.11-a`, `43.11-b` | [phantoimexe/Fortnite-Replays](https://github.com/phantoimexe/Fortnite-Replays) |

## Checking a new game version

1. Record a match with the new version and put the replay in a folder. A full match with kills covers the most.
2. Run the tests with it:

   ```bash
   FORTNITE_REPLAYS=/path/to/folder cargo test
   ```

3. If tests fail, the message tells what changed:

   | Message | Meaning |
   | --- | --- |
   | `has something new` | A version number, event or field that no tested replay had. Often harmless. |
   | `type changed` | A field is there, but its value has a different layout. The decoder needs an update. |
   | `no …, was it renamed?` | Important data is missing. Look for its new name among the new fields. |
   | anything in `replays.rs` | The network stream does not parse, or it contradicts the events. |

   `cargo run --release --example fields -- new.replay PlayerState` shows the raw values.

4. Once all is well, add the replay to `download.py` if it is small and public, and accept the new format:

   ```bash
   UPDATE_KNOWN=1 FORTNITE_REPLAYS=/path/to/folder cargo test --test format_changes
   ```

   This adds to `known_format.txt` and rewrites `expected_results.txt`. Check the difference before committing: existing lines in `expected_results.txt` should only change if you meant to change the results.

A changed meaning with an unchanged layout, such as renumbered death causes, cannot be noticed.
