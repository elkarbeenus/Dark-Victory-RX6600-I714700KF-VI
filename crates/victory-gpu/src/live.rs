//! Settings the launcher's menus change while the title runs
//! (`VICTORY_LIVE_FILE`: lines `KEY=VALUE` with a number each, looked at at
//! most twice a second by whoever asks). A key the file does not name keeps
//! what its variable said at the start.
//!
//! The F1 menu changed everything at the next start; the picture's own
//! settings need no new start: the sharpening ([`crate::compose`]), the
//! indirect light's level and how much reflections may hold
//! ([`crate::ambient`]).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// The values as last read.
static VALUES: Mutex<Vec<(String, f32)>> = Mutex::new(Vec::new());

/// When the file was last looked at ([`crate::host::now_ms`]), plus one.
static LOOKED: AtomicU64 = AtomicU64::new(0);

fn path() -> Option<&'static str> {
    static PATH: OnceLock<Option<String>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var("VICTORY_LIVE_FILE").ok().filter(|p| !p.trim().is_empty())).as_deref()
}

/// The numbers of `text`'s lines `KEY=VALUE`, in order; lines that are not
/// such are left out.
fn parse(text: &str) -> Vec<(String, f32)> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let value = value.trim().replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite())?;
            Some((key.trim().to_owned(), value))
        })
        .collect()
}

fn look() {
    let Some(path) = path() else {
        return;
    };
    let now = crate::host::now_ms() + 1;
    let last = LOOKED.load(Ordering::Relaxed);
    if last != 0 && now.saturating_sub(last) < 500 {
        return;
    }
    if LOOKED.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_err() {
        return;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let values = parse(&text);
    let mut held = VALUES.lock().unwrap_or_else(|e| e.into_inner());
    if *held != values {
        tracing::info!(?values, path, "settings changed while the title runs (VICTORY_LIVE_FILE)");
        *held = values;
    }
}

/// What the file says of `key` now, if it names it.
pub(crate) fn value(key: &str) -> Option<f32> {
    look();
    VALUES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| k == key).map(|&(_, v)| v)
}

#[cfg(test)]
mod tests {
    #[test]
    fn lines_of_numbers_are_read() {
        let read = super::parse("# a note\nVICTORY_SHARPEN=0.6\nVICTORY_AMBIENT = 0,8\nVICTORY_X=nan\nbroken\n");
        assert_eq!(read, [("VICTORY_SHARPEN".to_string(), 0.6), ("VICTORY_AMBIENT".to_string(), 0.8)]);
    }
}
