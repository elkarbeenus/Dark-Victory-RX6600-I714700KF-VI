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
    words: [u32; 32],
    len: usize,
}

thread_local! {
    static LAST: Cell<Option<Last>> = const { Cell::new(None) };
    /// The length of the run going on.
    static RUN: Cell<u32> = const { Cell::new(0) };
}

/// Runs of one pipeline by length: 1, 2, 3-4, 5-8, 9-16, 17-64, longer; and
/// direct mesh dispatches.
static LENGTHS: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

fn ended() {
    let n = RUN.with(|r| r.replace(0));
    let bin = match n {
        0 => return,
        1 => 0,
        2 => 1,
        3..=4 => 2,
        5..=8 => 3,
        9..=16 => 4,
        17..=64 => 5,
        _ => 6,
    };
    LENGTHS[bin].fetch_add(1, Relaxed);
}

static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// Same-pipeline neighbours by how many user data words differ: 1, 2, 3-4,
/// 5-8, more, other length; and the sum of the user data's length.
static DIFFER: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
/// Which word positions differ (bit n: word n), over the line.
static WHERE: AtomicU64 = AtomicU64::new(0);

fn hash(words: &[u32]) -> u64 {
    words.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &w| {
        (h ^ u64::from(w)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A mesh execution: `args` and `bytes` the span of its argument records
/// (0 for a direct dispatch).
pub(crate) fn note(list: usize, pso: usize, user: &[u32], args: u64, bytes: u64) {
    let words = user;
    let user = hash(words);
    COUNTS[0].fetch_add(1, Relaxed);
    if args == 0 {
        LENGTHS[7].fetch_add(1, Relaxed);
    }
    let mut kept = [0u32; 32];
    let len = words.len().min(32);
    kept[..len].copy_from_slice(&words[..len]);
    let last = LAST.with(|l| {
        l.replace(Some(Last { list, pso, user, end: args + bytes, words: kept, len }))
    });
    let same = last.is_some_and(|last| last.list == list && last.pso == pso);
    if !same {
        ended();
    }
    RUN.with(|r| r.set(r.get() + 1));
    if let Some(last) = last
        && same
    {
        COUNTS[1].fetch_add(1, Relaxed);
        DIFFER[6].fetch_add(len as u64, Relaxed);
        if last.len == len {
            let mut mask = 0u64;
            for i in 0..len {
                if last.words[i] != kept[i] {
                    mask |= 1 << i;
                }
            }
            WHERE.fetch_or(mask, Relaxed);
            let n = mask.count_ones();
            let bin = match n {
                0 => None,
                1 => Some(0),
                2 => Some(1),
                3..=4 => Some(2),
                5..=8 => Some(3),
                _ => Some(4),
            };
            if let Some(b) = bin {
                DIFFER[b].fetch_add(1, Relaxed);
            }
        } else {
            DIFFER[5].fetch_add(1, Relaxed);
        }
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
    ended();
}

pub(crate) fn line(frames: f64) {
    let [calls, pso, root, contiguous] = COUNTS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
    if calls > 0.0 {
        tracing::info!(
            "mesh runs per frame: {calls:.0} mesh calls, {pso:.0} right after one of the same pipeline, {root:.0} of them with the same root constants, {contiguous:.0} of those with arguments right behind the previous ones"
        );
        let n = LENGTHS.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
        tracing::info!(
            "mesh runs per frame by length: 1: {:.0}, 2: {:.0}, 3-4: {:.0}, 5-8: {:.0}, 9-16: {:.0}, 17-64: {:.0}, longer: {:.0}; direct mesh dispatches {:.0}",
            n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7]
        );
        let d = DIFFER.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
        let at = WHERE.swap(0, Relaxed);
        tracing::info!(
            "mesh runs per frame: of the same-pipeline neighbours, user data words differing: 1 in {:.0}, 2 in {:.0}, 3-4 in {:.0}, 5-8 in {:.0}, more in {:.0}, another length {:.0}; words per call {:.1}; positions that differed {at:#x}",
            d[0], d[1], d[2], d[3], d[4], d[5], if pso > 0.0 { d[6] / pso } else { 0.0 }
        );
    }
}
