//! Diagnostics: how mesh executions follow each other in a list, to judge
//! whether they could be merged into fewer calls. A run continues while
//! nothing but mesh executions of the same pipeline come one after the
//! other on a list (no barrier, draw or dispatch between). Counted per
//! frame: mesh calls, those that follow one of the same pipeline, of them
//! those with the same root constants too, and of those the ones whose
//! arguments start where the previous call's ended (one call could run both).

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Clone, Copy)]
struct Last {
    list: usize,
    pso: usize,
    user: u64,
    end: u64,
}

thread_local! {
    static LAST: Cell<Option<Last>> = const { Cell::new(None) };
}

static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn hash(words: &[u32]) -> u64 {
    words.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &w| {
        (h ^ u64::from(w)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A mesh execution: `args` and `bytes` the span of its argument records
/// (0 for a direct dispatch).
pub(crate) fn note(list: usize, pso: usize, user: &[u32], args: u64, bytes: u64) {
    let user = hash(user);
    COUNTS[0].fetch_add(1, Relaxed);
    let last = LAST.with(|l| l.replace(Some(Last { list, pso, user, end: args + bytes })));
    if let Some(last) = last
        && last.list == list
        && last.pso == pso
    {
        COUNTS[1].fetch_add(1, Relaxed);
        if last.user == user {
            COUNTS[2].fetch_add(1, Relaxed);
            if args != 0 && last.end == args {
                COUNTS[3].fetch_add(1, Relaxed);
            }
        }
    }
}

/// Anything else recorded on this thread's list: the run ends.
pub(crate) fn brk() {
    LAST.with(|l| l.set(None));
}

pub(crate) fn line(frames: f64) {
    let [calls, pso, root, contiguous] = COUNTS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
    if calls > 0.0 {
        tracing::info!(
            "mesh runs per frame: {calls:.0} mesh calls, {pso:.0} right after one of the same pipeline, {root:.0} of them with the same root constants, {contiguous:.0} of those with arguments right behind the previous ones"
        );
    }
}
