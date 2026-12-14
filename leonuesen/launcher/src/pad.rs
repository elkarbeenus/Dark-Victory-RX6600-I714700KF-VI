//! Controller input for the window: Steam's virtual pad (Game Mode) or any evdev gamepad.
//! D-pad / left stick move the focus, A selects, B goes back, LB/RB switch tabs, Start plays.
//! Turned off with `LEONUESEN_PAD=0`; without readable gamepads nothing happens.

use evdev::{AbsoluteAxisCode, Device, EventType, KeyCode};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadAction {
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
    PrevTab,
    NextTab,
    Play,
}

pub struct Pad {
    rx: Receiver<PadAction>,
    last: Option<(PadAction, Instant)>,
    pub count: usize,
}

fn is_gamepad(d: &Device) -> bool {
    d.supported_keys().is_some_and(|k| k.contains(KeyCode::BTN_SOUTH) && k.contains(KeyCode::BTN_EAST))
}

/// The stick's position as -1, 0 or 1 (past half of its travel).
fn stick_dir(value: i32, min: i32, max: i32) -> i32 {
    let mid = (min + max) / 2;
    let half = ((max - min) / 4).max(1);
    if value > mid + half {
        1
    } else if value < mid - half {
        -1
    } else {
        0
    }
}

fn watch(mut dev: Device, tx: Sender<PadAction>, repaint: impl Fn() + Send + 'static) {
    let range = |code: AbsoluteAxisCode| {
        dev.get_absinfo()
            .ok()
            .and_then(|mut it| it.find(|(c, _)| *c == code).map(|(_, i)| (i.minimum(), i.maximum())))
            .unwrap_or((-32768, 32767))
    };
    let (xr, yr) = (range(AbsoluteAxisCode::ABS_X), range(AbsoluteAxisCode::ABS_Y));
    let (mut sx, mut sy) = (0, 0);
    loop {
        let Ok(events) = dev.fetch_events() else { return };
        let mut sent = false;
        for ev in events {
            let send = |a: PadAction| tx.send(a).is_ok();
            let ok = match ev.event_type() {
                EventType::KEY if ev.value() == 1 => match KeyCode(ev.code()) {
                    KeyCode::BTN_SOUTH => send(PadAction::Select),
                    KeyCode::BTN_EAST => send(PadAction::Back),
                    KeyCode::BTN_TL => send(PadAction::PrevTab),
                    KeyCode::BTN_TR => send(PadAction::NextTab),
                    KeyCode::BTN_START => send(PadAction::Play),
                    KeyCode::BTN_DPAD_UP => send(PadAction::Up),
                    KeyCode::BTN_DPAD_DOWN => send(PadAction::Down),
                    KeyCode::BTN_DPAD_LEFT => send(PadAction::Left),
                    KeyCode::BTN_DPAD_RIGHT => send(PadAction::Right),
                    _ => true,
                },
                EventType::ABSOLUTE => match AbsoluteAxisCode(ev.code()) {
                    AbsoluteAxisCode::ABS_HAT0X if ev.value() != 0 => send(if ev.value() < 0 { PadAction::Left } else { PadAction::Right }),
                    AbsoluteAxisCode::ABS_HAT0Y if ev.value() != 0 => send(if ev.value() < 0 { PadAction::Up } else { PadAction::Down }),
                    AbsoluteAxisCode::ABS_X => {
                        let d = stick_dir(ev.value(), xr.0, xr.1);
                        let r = if d != 0 && d != sx { send(if d < 0 { PadAction::Left } else { PadAction::Right }) } else { true };
                        sx = d;
                        r
                    }
                    AbsoluteAxisCode::ABS_Y => {
                        let d = stick_dir(ev.value(), yr.0, yr.1);
                        let r = if d != 0 && d != sy { send(if d < 0 { PadAction::Up } else { PadAction::Down }) } else { true };
                        sy = d;
                        r
                    }
                    _ => true,
                },
                _ => true,
            };
            if !ok {
                return;
            }
            sent = true;
        }
        if sent {
            repaint();
        }
    }
}

impl Pad {
    pub fn start(repaint: impl Fn() + Send + Clone + 'static) -> Self {
        let (tx, rx) = channel();
        let mut count = 0;
        if std::env::var("LEONUESEN_PAD").as_deref() != Ok("0") {
            let mut paths: Vec<_> = std::fs::read_dir("/dev/input")
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("event")))
                .collect();
            paths.sort();
            for p in paths {
                let Ok(dev) = Device::open(&p) else { continue };
                if !is_gamepad(&dev) {
                    continue;
                }
                count += 1;
                let (tx, repaint) = (tx.clone(), repaint.clone());
                std::thread::spawn(move || watch(dev, tx, repaint));
            }
        }
        Self { rx, last: None, count }
    }

    /// The actions since the last frame. The same action from a second pad within 40 ms (Steam's
    /// virtual pad and the real one) counts once.
    pub fn drain(&mut self) -> Vec<PadAction> {
        let mut out = Vec::new();
        while let Ok(a) = self.rx.try_recv() {
            let now = Instant::now();
            if let Some((l, t)) = self.last {
                if l == a && now.duration_since(t) < Duration::from_millis(40) {
                    continue;
                }
            }
            self.last = Some((a, now));
            out.push(a);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_needs_half_its_travel() {
        assert_eq!(stick_dir(0, -32768, 32767), 0);
        assert_eq!(stick_dir(9000, -32768, 32767), 0);
        assert_eq!(stick_dir(20000, -32768, 32767), 1);
        assert_eq!(stick_dir(-20000, -32768, 32767), -1);
        assert_eq!(stick_dir(200, 0, 255), 1);
        assert_eq!(stick_dir(128, 0, 255), 0);
    }
}
