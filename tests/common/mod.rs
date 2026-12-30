use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Runs a check on all replays, and reports all that fail instead of only the first.
pub fn for_each_replay(check: impl Fn(&str, &[u8]) + Sync) {
    let mut files = replays_in(&samples_dir());
    assert!(!files.is_empty(), "the sample replays are missing, run tests/replays/download.py");
    if let Some(dir) = std::env::var_os("FORTNITE_REPLAYS") {
        let more = replays_in(Path::new(&dir));
        assert!(!more.is_empty(), "no replays in FORTNITE_REPLAYS");
        files.extend(more);
    }
    let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let bytes = std::fs::read(path).unwrap();
                    let name = path.file_name().unwrap().to_string_lossy();
                    let run = std::panic::AssertUnwindSafe(|| check(&name, &bytes));
                    if std::panic::catch_unwind(run).is_err() {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let failed = failed.into_inner();
    assert!(failed == 0, "{failed} of {} replays failed, see above", files.len());
}

pub fn samples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/replays")
}

fn replays_in(dir: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut files: Vec<_> = files.map(|f| f.unwrap().path()).collect();
    files.retain(|p| p.extension().is_some_and(|e| e == "replay"));
    files.sort();
    files
}
