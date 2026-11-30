//! The stall report: when the title's pictures stop, what our code is doing.
//!
//! A test.35 run stopped showing pictures for 30 s, with one title thread
//! at 99 % and the card idle, until the title's own watchdog ended it; the
//! log could not tell whether a thread of the title waited inside our code
//! or our code had nothing left to do. Every span of ours
//! ([`crate::timeline::span`]) now also notes its name in a row of the
//! thread that opened it (a few stores to that thread's own row, no clock
//! read: the age is counted in whole seconds by the report's thread). The
//! report's thread (`victory-stall`, started at the first present) looks
//! once a second; when no picture came for 8 s, and again at 20 s (the
//! title's watchdog ends a frozen main loop at about 30 s), it logs every
//! span still open, by thread, oldest first, or that none is.
//!
//! `VICTORY_STALL_REPORT=0`: no report (the rows are still noted).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

/// Rows for threads that open spans; a thread past them is not noted.
const ROWS: usize = 256;
/// Spans noted inside one another per thread; deeper ones are counted only.
const DEPTH: usize = 6;
/// The report's times, seconds without a picture.
const FIRST: u64 = 8;
const AGAIN: u64 = 20;

struct Row {
    thread: AtomicU32,
    /// Spans open (may be more than [`DEPTH`]).
    depth: AtomicUsize,
    /// Each open span's name: its address shifted up 16 bits and its
    /// length below (user addresses fit in 48 bits, names in 16).
    name: [AtomicU64; DEPTH],
    /// The second ([`SECONDS`]) it was opened in.
    began: [AtomicU64; DEPTH],
}

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: Row = Row {
    thread: AtomicU32::new(0),
    depth: AtomicUsize::new(0),
    name: [const { AtomicU64::new(0) }; DEPTH],
    began: [const { AtomicU64::new(0) }; DEPTH],
};

static TABLE: [Row; ROWS] = [EMPTY; ROWS];
static TAKEN: AtomicUsize = AtomicUsize::new(0);
/// Whole seconds since the report's thread began, counted by it.
static SECONDS: AtomicU64 = AtomicU64::new(0);
/// The second the last picture was presented in, and its number.
static SHOWN_AT: AtomicU64 = AtomicU64::new(0);
static SHOWN: AtomicU64 = AtomicU64::new(0);
static STARTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// This thread's row (`usize::MAX`: none yet; [`ROWS`]: none to be had).
    static MINE: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
}

fn row() -> Option<&'static Row> {
    let at = MINE.with(|mine| {
        if mine.get() == usize::MAX {
            let at = TAKEN.fetch_add(1, Ordering::Relaxed).min(ROWS);
            if at < ROWS {
                TABLE[at].thread.store(thread_id(), Ordering::Relaxed);
            }
            mine.set(at);
        }
        mine.get()
    });
    TABLE.get(at)
}

#[cfg(windows)]
fn thread_id() -> u32 {
    // SAFETY: no arguments, no failure.
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }
}

#[cfg(not(windows))]
fn thread_id() -> u32 {
    0
}

fn pack(name: &'static str) -> u64 {
    let address = name.as_ptr() as u64;
    if address >> 48 != 0 || name.len() > 0xffff {
        return 0;
    }
    (address << 16) | name.len() as u64
}

fn unpack(packed: u64) -> &'static str {
    if packed == 0 {
        return "?";
    }
    let (address, len) = ((packed >> 16) as usize, (packed & 0xffff) as usize);
    // SAFETY: only [`pack`] stores these, from a `&'static str`: its bytes
    // live for the whole run and are UTF-8.
    unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(address as *const u8, len)) }
}

/// A span named `name` is opened on this thread: its place, for
/// [`renamed`] and [`left`].
#[inline]
pub(crate) fn entered(name: &'static str) -> u8 {
    let Some(row) = row() else { return u8::MAX };
    let depth = row.depth.load(Ordering::Relaxed);
    if let Some(slot) = row.name.get(depth) {
        slot.store(pack(name), Ordering::Relaxed);
        row.began[depth].store(SECONDS.load(Ordering::Relaxed), Ordering::Relaxed);
    }
    row.depth.store(depth + 1, Ordering::Release);
    depth.min(usize::from(u8::MAX - 1)) as u8
}

/// The span at `at` ends and one named `name` begins in its place.
#[inline]
pub(crate) fn renamed(at: u8, name: &'static str) {
    let Some(row) = row() else { return };
    if let Some(slot) = row.name.get(usize::from(at)) {
        slot.store(pack(name), Ordering::Relaxed);
        row.began[usize::from(at)].store(SECONDS.load(Ordering::Relaxed), Ordering::Relaxed);
    }
}

/// The span at `at` (and any left open inside it) has ended.
#[inline]
pub(crate) fn left(at: u8) {
    if at == u8::MAX {
        return;
    }
    if let Some(row) = row() {
        row.depth.store(usize::from(at), Ordering::Release);
    }
}

/// A picture was presented: noted, and the report's thread started with
/// the first.
pub(crate) fn presented(frame: u64) {
    SHOWN.store(frame, Ordering::Relaxed);
    SHOWN_AT.store(SECONDS.load(Ordering::Relaxed), Ordering::Relaxed);
    if STARTED.swap(true, Ordering::Relaxed) || std::env::var_os("VICTORY_STALL_REPORT").is_some_and(|v| v == "0") {
        return;
    }
    // The report's own thread: it only sleeps, counts seconds and, during
    // a stall, reads the rows and logs.
    let _ = std::thread::Builder::new().name("victory-stall".into()).spawn(|| {
        let start = std::time::Instant::now();
        let mut reported = (0, 0);
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let now = start.elapsed().as_secs();
            SECONDS.store(now, Ordering::Relaxed);
            let frame = SHOWN.load(Ordering::Relaxed);
            let quiet = now.saturating_sub(SHOWN_AT.load(Ordering::Relaxed));
            if reported.0 != frame {
                reported = (frame, 0);
            }
            for (n, at) in [FIRST, AGAIN].into_iter().enumerate() {
                if quiet >= at && reported.1 <= n {
                    reported.1 = n + 1;
                    report(frame, quiet, now);
                }
            }
        }
    });
}

/// Every span still open, by thread.
fn report(frame: u64, quiet: u64, now: u64) {
    let mut open: Vec<(u64, String)> = Vec::new();
    for row in TABLE.iter().take(TAKEN.load(Ordering::Relaxed).min(ROWS)) {
        let depth = row.depth.load(Ordering::Acquire);
        if depth == 0 {
            continue;
        }
        let oldest = now.saturating_sub(row.began[0].load(Ordering::Relaxed));
        let mut line = format!("thread {}:", row.thread.load(Ordering::Relaxed));
        for at in 0..depth.min(DEPTH) {
            let began = row.began[at].load(Ordering::Relaxed);
            line.push_str(&format!(
                " {}\"{}\" for {} s",
                if at == 0 { "" } else { "> " },
                unpack(row.name[at].load(Ordering::Relaxed)),
                now.saturating_sub(began)
            ));
        }
        if depth > DEPTH {
            line.push_str(&format!(" (and {} more inside)", depth - DEPTH));
        }
        open.push((oldest, line));
    }
    open.sort_by_key(|o| std::cmp::Reverse(o.0));
    if open.is_empty() {
        tracing::warn!(
            "no picture for {quiet} s (since frame {frame}): none of our spans is open, so no thread waits inside our code; the title waits for something of its own (or for a value it expects us to have written)"
        );
    } else {
        let lines: Vec<String> = open.into_iter().map(|(_, line)| line).collect();
        tracing::warn!(
            "no picture for {quiet} s (since frame {frame}): our spans still open, oldest first: {}",
            lines.join("; ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_spans_are_noted_in_their_threads_row_and_cleared() {
        let outer = entered("outer");
        let inner = entered("inner");
        let row = row().expect("a row");
        assert_eq!(row.depth.load(Ordering::Relaxed), usize::from(outer) + 2);
        assert_eq!(unpack(row.name[usize::from(inner)].load(Ordering::Relaxed)), "inner");
        renamed(inner, "inner, next");
        assert_eq!(unpack(row.name[usize::from(inner)].load(Ordering::Relaxed)), "inner, next");
        left(inner);
        assert_eq!(row.depth.load(Ordering::Relaxed), usize::from(inner));
        left(outer);
        assert_eq!(row.depth.load(Ordering::Relaxed), usize::from(outer));
        assert_eq!(unpack(pack("a name")), "a name");
    }
}
