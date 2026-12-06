//! A pad tape: the first pad's state over time, recorded while playing
//! (`VICTORY_PAD_RECORD=<file>`, the route `record`) and played back in a
//! benchmark run (`VICTORY_PAD_REPLAY=<file>`, the route `replay`): the
//! player walks, runs, drives and looks about as the person did, with the
//! game's own animation and collision.
//!
//! The tape's clock starts when the route starts (the player in the world,
//! noon and clear weather set): [`start`]. One line per change of the pad:
//! `seconds buttons left_trigger right_trigger left_x left_y right_x right_y`.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// One state of the pad: the buttons' bits, then the triggers and sticks
/// (as the layer's pad state has them).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub buttons: u32,
    pub axes: [f32; 6],
}

static START: OnceLock<Instant> = OnceLock::new();
static START_AT: OnceLock<(f32, f32, f32)> = OnceLock::new();

/// Where the player stood when the recording began (written at the tape's
/// head; a replay puts the player there, facing north, before it starts).
pub fn set_start_at(at: (f32, f32, f32)) {
    let _ = START_AT.set(at);
}

/// The tape's clock starts (once).
pub fn start() {
    let _ = START.set(Instant::now());
}

/// Seconds since the tape's clock started, if it has.
pub fn since() -> Option<f64> {
    START.get().map(|s| s.elapsed().as_secs_f64())
}

/// A tape read back: samples in time order.
#[derive(Debug, Default, PartialEq)]
pub struct Tape {
    samples: Vec<(f64, Sample)>,
    /// Where the recording began (`# start x y z`), if written.
    pub start: Option<(f32, f32, f32)>,
}

impl Tape {
    /// Parses a tape's text; lines that do not parse are left out.
    pub fn parse(text: &str) -> Tape {
        let start = text.lines().find_map(|line| {
            let mut it = line.strip_prefix("# start ")?.split_whitespace();
            let mut p = [0f32; 3];
            for v in &mut p {
                *v = it.next()?.parse().ok()?;
            }
            p.iter()
                .all(|v| v.is_finite())
                .then_some((p[0], p[1], p[2]))
        });
        let mut samples: Vec<(f64, Sample)> = text
            .lines()
            .filter_map(|line| {
                let mut it = line.split_whitespace();
                let t: f64 = it.next()?.parse().ok()?;
                let buttons: u32 = it.next()?.parse().ok()?;
                let mut axes = [0f32; 6];
                for a in &mut axes {
                    *a = it.next()?.parse().ok()?;
                }
                t.is_finite().then_some((t, Sample { buttons, axes }))
            })
            .collect();
        samples.sort_by(|a, b| a.0.total_cmp(&b.0));
        Tape { samples, start }
    }

    /// The pad at `t` seconds: the last sample at or before it; untouched
    /// before the first; none after the tape's end.
    pub fn at(&self, t: f64) -> Option<Sample> {
        let (last_t, _) = self.samples.last()?;
        if t > *last_t + 0.5 {
            return None;
        }
        let i = self.samples.partition_point(|(st, _)| *st <= t);
        Some(if i == 0 {
            Sample::default()
        } else {
            self.samples[i - 1].1
        })
    }

    /// The tape's length in seconds.
    pub fn seconds(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.0)
    }
}

/// The tape asked for with `VICTORY_PAD_REPLAY`, read once.
pub fn replay() -> Option<&'static Tape> {
    static TAPE: OnceLock<Option<Tape>> = OnceLock::new();
    TAPE.get_or_init(|| {
        let path = std::env::var("VICTORY_PAD_REPLAY").ok()?;
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let tape = Tape::parse(&text);
                tracing::info!(
                    path = %path,
                    seconds = tape.seconds(),
                    "pad tape: playing back from the route's start"
                );
                Some(tape)
            }
            Err(e) => {
                tracing::warn!(path = %path, "pad tape: not read: {e}");
                None
            }
        }
    })
    .as_ref()
}

/// The pad played back now, if a tape is being played.
pub fn playing() -> Option<Sample> {
    let t = since()?;
    replay()?.at(t)
}

/// One line of a tape.
pub fn line(t: f64, s: &Sample) -> String {
    let a = s.axes;
    format!(
        "{t:.3} {} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}\n",
        s.buttons, a[0], a[1], a[2], a[3], a[4], a[5]
    )
}

struct Recording {
    file: std::fs::File,
    last: Option<Sample>,
    flushed: Instant,
}

/// Records `s` (the first pad now) when `VICTORY_PAD_RECORD` names a file
/// and the tape's clock runs: a line when the pad changed.
pub fn record(s: &Sample) {
    static REC: OnceLock<Option<Mutex<Recording>>> = OnceLock::new();
    let Some(t) = since() else {
        return;
    };
    let Some(rec) = REC
        .get_or_init(|| {
            let path = std::env::var("VICTORY_PAD_RECORD").ok()?;
            match std::fs::File::create(&path) {
                Ok(mut file) => {
                    if let Some((x, y, z)) = START_AT.get() {
                        let _ = writeln!(file, "# start {x:.2} {y:.2} {z:.2}");
                    }
                    tracing::info!(path = %path, "pad tape: recording the first pad");
                    Some(Mutex::new(Recording {
                        file,
                        last: None,
                        flushed: Instant::now(),
                    }))
                }
                Err(e) => {
                    tracing::warn!(path = %path, "pad tape: not recording: {e}");
                    None
                }
            }
        })
        .as_ref()
    else {
        return;
    };
    let mut r = rec.lock().unwrap_or_else(|e| e.into_inner());
    if r.last.as_ref() != Some(s) {
        r.last = Some(*s);
        let _ = r.file.write_all(line(t, s).as_bytes());
    }
    if r.flushed.elapsed().as_secs() >= 1 {
        r.flushed = Instant::now();
        let _ = r.file.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tape_reads_back_what_was_written() {
        let a = Sample {
            buttons: 4,
            axes: [0.0, 1.0, 0.0, 0.75, -0.5, 0.0],
        };
        let b = Sample {
            buttons: 0,
            axes: [0.0; 6],
        };
        let text = format!("# start 1.5 -2 3\n{}junk\n{}", line(1.0, &a), line(2.5, &b));
        let tape = Tape::parse(&text);
        assert_eq!(tape.start, Some((1.5, -2.0, 3.0)));
        assert_eq!(tape.seconds(), 2.5);
        assert_eq!(tape.at(0.5), Some(Sample::default()));
        assert_eq!(tape.at(1.0), Some(a));
        assert_eq!(tape.at(2.0), Some(a));
        assert_eq!(tape.at(2.6), Some(b));
        assert_eq!(tape.at(3.5), None);
    }
}
