//! Progress for a launcher that cannot see this program's output: through
//! Proton the terminal is not the program's. With `VICTORY_PROGRESS_FILE=<path>`
//! the long commands (`shaders`, `warm`) rewrite one line,
//! `<phase> <done> <total> <seconds>`, by a rename (never half written),
//! about once a second, and at every change of phase and at the end.
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Where the line goes, if anywhere.
fn file() -> Option<&'static PathBuf> {
    static FILE: OnceLock<Option<PathBuf>> = OnceLock::new();
    FILE.get_or_init(|| {
        std::env::var_os("VICTORY_PROGRESS_FILE")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
    })
    .as_ref()
}

/// Notes `done` of `total` in `phase`, `started` being when the command
/// began. Cheap when there is no file or the last line is under a second
/// old (the same phase and not finished); safe from any thread.
pub fn note(phase: &str, done: usize, total: usize, started: Instant) {
    static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let Some(path) = file() else { return };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, was)) = last.as_ref()
        && was == phase
        && done < total
        && at.elapsed() < Duration::from_secs(1)
    {
        return;
    }
    let line = format!("{phase} {done} {total} {:.0}\n", started.elapsed().as_secs_f64());
    let part = path.with_extension("part");
    if std::fs::write(&part, line).is_ok() {
        let _ = std::fs::rename(&part, path);
    }
    *last = Some((Instant::now(), phase.to_owned()));
}
