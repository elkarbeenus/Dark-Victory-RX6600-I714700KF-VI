//! A benchmark run ([`victory_core::bench`]): the frames presented are
//! timed from the first one, and when the time is up the frame about to be
//! presented, panel included, is saved as `screenshot.png` with the figures
//! (`bench_stats.txt`) in `VICTORY_BENCH_DIR`, and the game ends.
//!
//! With a route (`VICTORY_BENCH_ROUTE`) the frames are timed from the
//! route's start, after [`bench::ROUTE_SKIPPED_SECONDS`] of route warm-up; a
//! route that cannot start is not recorded as one and the run is timed and
//! skipped as a normal benchmark.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use victory_core::bench::{self, Recorder, Route, RouteState};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

/// The longest a benchmark run waits for its route to start.
const ROUTE_WAIT: Duration = Duration::from_secs(600);

#[derive(Default)]
struct Run {
    /// The first frame presented, while waiting for the route.
    first: Option<Instant>,
    started: Option<Instant>,
    last: Option<Instant>,
    sampled: Option<Instant>,
    frames: Recorder,
    vram_peak: u64,
    ram_peak: u64,
    /// Seconds from the route's start to the frame the route stopped on.
    route_stopped_at: Option<f64>,
    /// The last frames read back, oldest first (`VICTORY_BENCH_SHOTS`).
    shots: Vec<Option<ReadBack>>,
    /// When the next frame along the run is due, and when the last was taken
    /// (seconds from the start).
    along_next: Option<f64>,
    along_at: f64,
}

/// How many frames in a row end a run, each saved (`VICTORY_BENCH_SHOTS`,
/// 1 to 8; 1 by default: `screenshot.png` alone). With more, the frames
/// before the last are `shot-1.png` ... and `bench_stats.txt` gets
/// `flicker=`: the mean change of a pixel between frames in a row, in
/// percent of full scale (with the camera still: what flickers).
fn shots_wanted() -> usize {
    std::env::var("VICTORY_BENCH_SHOTS")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .map_or(1, |n| n.clamp(1, 8))
}

/// Seconds between frames saved along a run (`VICTORY_BENCH_SHOT_EVERY`,
/// 5 to 600; 0 or unset: none), as `along-<seconds>.png`.
fn along_every() -> Option<f64> {
    static EVERY: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *EVERY.get_or_init(|| {
        std::env::var("VICTORY_BENCH_SHOT_EVERY")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|s| *s > 0.0)
            .map(|s| s.clamp(5.0, 600.0))
    })
}

/// Whether the frame being presented is one to save along the run.
pub(crate) fn along_due() -> bool {
    if !bench::running() {
        return false;
    }
    let Some(every) = along_every() else {
        return false;
    };
    with(|r| {
        let Some(started) = r.started else {
            return false;
        };
        let at = started.elapsed().as_secs_f64();
        let next = r.along_next.unwrap_or(every);
        if at >= next {
            r.along_next = Some(next + every);
            r.along_at = at;
            true
        } else {
            false
        }
    })
}

/// Saves a frame read back along the run.
pub(crate) fn save_along(shot: Option<ReadBack>) {
    let Some((buffer, footprint)) = shot else {
        return;
    };
    let folder = PathBuf::from(std::env::var_os("VICTORY_BENCH_DIR").unwrap_or_default());
    let at = with(|r| r.along_at);
    if let Err(e) = save(
        &buffer,
        &footprint,
        &folder.join(format!("along-{at:03.0}.png")),
    ) {
        tracing::warn!(error = %e, "benchmark: no screenshot along the run");
    }
}

/// Keeps the frame read back at a run's end; the frames to save once there
/// are as many as asked for.
pub(crate) fn keep(shot: Option<ReadBack>) -> Option<Vec<Option<ReadBack>>> {
    with(|r| {
        r.shots.push(shot);
        (r.shots.len() >= shots_wanted()).then(|| std::mem::take(&mut r.shots))
    })
}

/// How a run's route frames are summarized and labelled.
#[derive(Debug, PartialEq)]
struct RouteAccounting {
    ran: bool,
    failed: bool,
    invalid: bool,
    status: &'static str,
    skip: f64,
    end: Option<f64>,
}

/// The accounting for a requested route and its final state.
fn route_accounting(
    route: Option<Route>,
    state: RouteState,
    stopped_at: Option<f64>,
) -> RouteAccounting {
    if route.is_none() {
        return RouteAccounting {
            ran: false,
            failed: false,
            invalid: false,
            status: "none",
            skip: 0.0,
            end: None,
        };
    }
    match state {
        RouteState::Pending | RouteState::Failed => RouteAccounting {
            ran: false,
            failed: true,
            invalid: false,
            status: "failed",
            skip: 0.0,
            end: None,
        },
        RouteState::FailedAfterSetup => RouteAccounting {
            ran: false,
            failed: true,
            invalid: true,
            status: "failed_after_setup",
            skip: 0.0,
            end: None,
        },
        RouteState::Running => RouteAccounting {
            ran: true,
            failed: false,
            invalid: false,
            status: "ran",
            skip: bench::ROUTE_SKIPPED_SECONDS,
            end: None,
        },
        RouteState::Stopped => RouteAccounting {
            ran: true,
            failed: false,
            invalid: false,
            status: "stopped",
            skip: if stopped_at.is_some_and(|stopped| stopped < bench::ROUTE_SKIPPED_SECONDS) {
                0.0
            } else {
                bench::ROUTE_SKIPPED_SECONDS
            },
            end: stopped_at,
        },
    }
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Run) -> T) -> T {
    let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner());
    f(run.get_or_insert_with(Run::default))
}

/// Whether the frame being presented is the run's last.
pub(crate) fn due() -> bool {
    if !bench::running() {
        return false;
    }
    let time = Duration::from_secs(60 * bench::minutes());
    with(|r| r.started.is_some_and(|s| s.elapsed() >= time))
}

/// A frame was presented; `memory` (video memory and the process's own, in
/// bytes) is asked once a second.
pub(crate) fn presented(memory: impl FnOnce() -> (u64, u64)) {
    if !bench::running() {
        return;
    }
    let now = Instant::now();
    let route = bench::route();
    with(|r| {
        if r.started.is_none() {
            if route.is_some() {
                match bench::route_state() {
                    RouteState::Pending => {
                        if now.duration_since(*r.first.get_or_insert(now)) < ROUTE_WAIT {
                            return;
                        }
                        tracing::warn!(
                            "benchmark: the route did not start in {} s; timing a normal run from now",
                            ROUTE_WAIT.as_secs()
                        );
                        bench::set_route_state(RouteState::Failed);
                    }
                    RouteState::Failed | RouteState::FailedAfterSetup => {}
                    RouteState::Running | RouteState::Stopped => {}
                }
            }
            r.started = Some(now);
        }
        if route.is_some()
            && r.route_stopped_at.is_none()
            && bench::route_state() == RouteState::Stopped
            && let Some(started) = r.started
        {
            r.route_stopped_at = Some(now.duration_since(started).as_secs_f64());
        }
        if let Some(last) = r.last.replace(now) {
            r.frames.add(now.duration_since(last).as_secs_f64());
        }
        if r.sampled
            .is_none_or(|s| now.duration_since(s) >= Duration::from_secs(1))
        {
            r.sampled = Some(now);
            let (vram, ram) = memory();
            r.vram_peak = r.vram_peak.max(vram);
            r.ram_peak = r.ram_peak.max(ram);
        }
    });
}

pub(crate) type ReadBack = (ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT);

/// Records a copy of `texture` (in the copy-source state) into a readback
/// buffer.
pub(crate) fn read_back(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    texture: &ID3D12Resource,
) -> Option<ReadBack> {
    let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let mut total = 0;
    // SAFETY: a live texture; outputs for one subresource.
    unsafe {
        let desc = texture.GetDesc();
        device.GetCopyableFootprints(
            &desc,
            0,
            1,
            0,
            Some(&mut footprint),
            None,
            None,
            Some(&mut total),
        );
    }
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_READBACK,
        ..Default::default()
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: total,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: plain creation; an open list; locations naming live resources.
    unsafe {
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut buffer,
            )
            .ok()?;
        let buffer = buffer?;
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&buffer),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: footprint,
            },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(texture),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        Some((buffer, footprint))
    }
}

/// Writes the screenshot (if the last frame was read back) and the figures,
/// and ends the game.
pub(crate) fn finish(shots: Vec<Option<ReadBack>>) -> ! {
    let folder = PathBuf::from(std::env::var_os("VICTORY_BENCH_DIR").unwrap_or_default());
    let mut text = String::new();
    let count = shots.len();
    let mut frames: Vec<Vec<u8>> = Vec::new();
    for (i, shot) in shots.into_iter().enumerate() {
        let Some((buffer, footprint)) = shot else {
            continue;
        };
        let name = if i + 1 == count {
            "screenshot.png".to_string()
        } else {
            format!("shot-{}.png", i + 1)
        };
        match save(&buffer, &footprint, &folder.join(name)) {
            Ok((w, h, rgb)) => {
                if i + 1 == count {
                    text.push_str(&format!("width={w}\nheight={h}\n"));
                }
                frames.push(rgb);
            }
            Err(e) => tracing::warn!(error = %e, "benchmark: no screenshot"),
        }
    }
    if let Some(f) = flicker(&frames) {
        text.push_str(&format!("flicker={f:.2}\n"));
    }
    let route = bench::route();
    let state = bench::route_state();
    with(|r| {
        if state == RouteState::Stopped
            && r.route_stopped_at.is_none()
            && let Some(started) = r.started
        {
            r.route_stopped_at = Some(started.elapsed().as_secs_f64());
        }
        let accounting = route_accounting(route, state, r.route_stopped_at);
        if accounting.ran {
            let route = route.expect("checked above");
            text.push_str(&format!("route={}\n", route.name()));
            text.push_str(&format!("route_status={}\n", accounting.status));
            if let Some(stopped) = r.route_stopped_at {
                text.push_str(&format!("route_stopped_at={stopped:.1}\n"));
            }
            text.push_str(&format!("route_skip={:.0}\n", accounting.skip));
        } else if accounting.failed {
            text.push_str("route_failed=1\n");
            text.push_str(&format!("route_status={}\n", accounting.status));
            if accounting.invalid {
                text.push_str("route_invalid=1\n");
            }
        }
        let summary = if accounting.ran {
            r.frames.summary_between(accounting.skip, accounting.end)
        } else {
            r.frames.summary()
        };
        if let Some(s) = summary {
            text.push_str(&format!(
                "seconds={:.0}\nframes={}\naverage={:.1}\nlow_1pct={:.1}\nlowest={:.1}\nhighest={:.1}\n",
                s.seconds, s.frames, s.average, s.low_1pct, s.lowest, s.highest
            ));
            // Lossless Scaling's frames, made after the title's present: the
            // screen's rate is the title's times the multiplier.
            if let Some(m) = crate::framegen::lsfg_multiplier() {
                text.push_str(&format!(
                    "lsfg={m}
output_average={:.1}
output_low_1pct={:.1}
",
                    s.average * f64::from(m),
                    s.low_1pct * f64::from(m)
                ));
            }
        }
        let gb = |b: u64| b as f64 / f64::from(1u32 << 30);
        text.push_str(&format!(
            "vram_gb={:.1}\nram_gb={:.1}\n",
            gb(r.vram_peak),
            gb(r.ram_peak)
        ));
    });
    if let Err(e) = std::fs::write(folder.join("bench_stats.txt"), text) {
        tracing::warn!(error = %e, "benchmark: figures not written");
    }
    tracing::info!(folder = %folder.display(), "benchmark: done, closing");
    std::process::exit(0);
}

/// A read back frame as an 8-bit RGB PNG.
fn save(
    buffer: &ID3D12Resource,
    footprint: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    path: &std::path::Path,
) -> Result<(u32, u32, Vec<u8>), String> {
    let f = footprint.Footprint;
    let rgb: fn(&[u8]) -> [u8; 3] = match f.Format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => |p| [p[0], p[1], p[2]],
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => |p| [p[2], p[1], p[0]],
        DXGI_FORMAT_R10G10B10A2_UNORM => |p| {
            let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
            [0, 10, 20].map(|s| (v >> (s + 2)) as u8)
        },
        other => return Err(format!("format {} is not known", other.0)),
    };
    let mut raw = Vec::with_capacity((f.Width as usize * 3 + 1) * f.Height as usize);
    let mut data = std::ptr::null_mut();
    // SAFETY: the copy was waited for; the mapping spans the footprint's rows.
    unsafe {
        buffer
            .Map(0, None, Some(&mut data))
            .map_err(|e| e.to_string())?;
        let pitch = f.RowPitch as usize;
        for y in 0..f.Height as usize {
            let row =
                std::slice::from_raw_parts(data.cast::<u8>().add(y * pitch), f.Width as usize * 4);
            // Filter byte 0.
            raw.push(0);
            for p in row.chunks_exact(4) {
                raw.extend(rgb(p));
            }
        }
        buffer.Unmap(0, None);
    }
    std::fs::write(path, png(f.Width, f.Height, &raw)).map_err(|e| e.to_string())?;
    Ok((f.Width, f.Height, raw))
}

/// The mean change of a byte between frames in a row, in percent of full
/// scale; none with fewer than two frames of one size.
fn flicker(frames: &[Vec<u8>]) -> Option<f64> {
    let pairs: Vec<f64> = frames
        .windows(2)
        .filter(|w| w[0].len() == w[1].len() && !w[0].is_empty())
        .map(|w| {
            let sum: u64 = w[0]
                .iter()
                .zip(&w[1])
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            sum as f64 / w[0].len() as f64 / 255.0 * 100.0
        })
        .collect();
    (!pairs.is_empty()).then(|| pairs.iter().sum::<f64>() / pairs.len() as f64)
}

/// A PNG of rows of RGB, each behind its filter byte.
fn png(width: u32, height: u32, raw: &[u8]) -> Vec<u8> {
    fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        png.extend((data.len() as u32).to_be_bytes());
        let start = png.len();
        png.extend(kind);
        png.extend(data);
        let mut crc = !0u32;
        for &b in &png[start..] {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
            }
        }
        png.extend((!crc).to_be_bytes());
    }
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]); // 8-bit RGB
    chunk(&mut png, b"IHDR", &header);
    let mut compressed = vec![0u8; zlib_rs::compress_bound(raw.len())];
    let (idat, _) = zlib_rs::compress_slice(&mut compressed, raw, zlib_rs::DeflateConfig::new(3));
    chunk(&mut png, b"IDAT", idat);
    chunk(&mut png, b"IEND", &[]);
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flicker_is_the_mean_change_between_frames() {
        assert_eq!(flicker(&[vec![0, 0]]), None);
        let f = flicker(&[vec![0, 0], vec![255, 0], vec![255, 0]]).unwrap();
        assert!((f - 25.0).abs() < 1e-9);
    }

    #[test]
    fn route_accounting_covers_every_state_and_stop_time() {
        let none = RouteAccounting {
            ran: false,
            failed: false,
            invalid: false,
            status: "none",
            skip: 0.0,
            end: None,
        };
        assert_eq!(route_accounting(None, RouteState::Pending, None), none);
        assert_eq!(
            route_accounting(Some(Route::Downtown), RouteState::Failed, None),
            RouteAccounting {
                ran: false,
                failed: true,
                invalid: false,
                status: "failed",
                skip: 0.0,
                end: None,
            }
        );
        assert_eq!(
            route_accounting(Some(Route::Downtown), RouteState::FailedAfterSetup, None),
            RouteAccounting {
                ran: false,
                failed: true,
                invalid: true,
                status: "failed_after_setup",
                skip: 0.0,
                end: None,
            }
        );
        assert_eq!(
            route_accounting(Some(Route::Downtown), RouteState::Running, None),
            RouteAccounting {
                ran: true,
                failed: false,
                invalid: false,
                status: "ran",
                skip: 30.0,
                end: None,
            }
        );
        assert_eq!(
            route_accounting(Some(Route::Drive), RouteState::Stopped, Some(42.5)),
            RouteAccounting {
                ran: true,
                failed: false,
                invalid: false,
                status: "stopped",
                skip: 30.0,
                end: Some(42.5),
            }
        );
        assert_eq!(
            route_accounting(Some(Route::Drive), RouteState::Stopped, Some(10.0)),
            RouteAccounting {
                ran: true,
                failed: false,
                invalid: false,
                status: "stopped",
                skip: 0.0,
                end: Some(10.0),
            }
        );
    }
}
