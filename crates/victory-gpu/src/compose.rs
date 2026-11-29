//! Two presented planes as one image: the console's display puts the second
//! (the interface) over the first (the scene), each scaled to the screen.
//! Compositor adapted from codec-d/cool_fox (GPL-3.0-or-later).
//!
//! The scene is sharpened on the way (`VICTORY_SHARPEN=<0..1>`, 0 unless
//! given; the menus change it while the title runs, [`crate::live`]): a
//! contrast-adaptive sharpening after AMD FidelityFX CAS (MIT), written anew
//! here, over the scene's own texels; the interface over it is left as it
//! is. The Series S profile's scene is upscaled by the title, and a window
//! smaller than the picture scales it down again: soft.
//!
//! On top, an overlay (`VICTORY_FPS=1`, also while the title runs,
//! [`crate::live`]): the frame rate and frame time, the card's busy share,
//! the process's share of the processors and the submitting thread's
//! preparing per frame, the card's memory against the budget the system
//! gives us, and the PC's memory; white characters on a dark box in the
//! upper left corner, in a font of 3x5 dots drawn by the same pass.

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, s};

use crate::host::Host;

const SOURCE: &str = r#"
#define RS "DescriptorTable(SRV(t0, numDescriptors=2), visibility=SHADER_VISIBILITY_PIXEL), RootConstants(num32BitConstants=48, b0, visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
Texture2D<float4> scene : register(t0);
Texture2D<float4> over : register(t1);
SamplerState smooth_ : register(s0);
struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };
[RootSignature(RS)]
V vs(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
cbuffer Look : register(b0) { float sharp; uint show; uint wide; uint rows; uint4 text[11]; };
// Characters of 3x5 dots from the space (32) to the underscore (95), a bit a
// dot from the top left, row by row: the space, %, -, ., /, :, 0-9, A-Z.
static const uint FONT[64] = {
    0, 0, 0, 0, 0, 21157, 0, 0,
    0, 0, 0, 0, 0, 448, 8192, 4772,
    31599, 29850, 29671, 31207, 18925, 31183, 31695, 18727,
    31727, 31215, 1040, 0, 0, 0, 0, 0,
    0, 23530, 15083, 25166, 15211, 29391, 4815, 27470,
    23533, 29847, 11044, 23277, 29257, 23549, 23403, 11114,
    4843, 26474, 23275, 14478, 9367, 31597, 11117, 24557,
    23213, 9389, 29351, 0, 0, 0, 0, 0
};
// The character at column `col` of line `row` (TEXT_COLS a line, a byte each).
static const uint TEXT_COLS = 24;
uint char_at(uint row, uint col) {
    uint i = row * TEXT_COLS + col;
    uint4 four = text[i / 16];
    uint word = (i / 4) % 4 == 0 ? four.x : (i / 4) % 4 == 1 ? four.y : (i / 4) % 4 == 2 ? four.z : four.w;
    return (word >> ((i % 4) * 8)) & 0xffu;
}
// The overlay's lines over the picture at pixel `at`: a dark box, white dots.
float3 numbers(float2 at, float3 c) {
    if (show == 0u || rows == 0u) return c;
    const float DOT = 3.0, CELL_W = 12.0, LINE_H = 21.0, PAD = 8.0;
    float2 lo = float2(12.0, 12.0);
    float2 hi = lo + float2(float(wide) * CELL_W + 2.0 * PAD - (CELL_W - 3.0 * DOT), float(rows) * LINE_H + 2.0 * PAD - (LINE_H - 5.0 * DOT));
    if (any(at < lo) || any(at >= hi)) return c;
    c *= 0.3;
    float2 p = at - lo - float2(PAD, PAD);
    if (p.x < 0.0 || p.y < 0.0) return c;
    uint row = uint(p.y / LINE_H), col = uint(p.x / CELL_W);
    if (row >= rows || col >= TEXT_COLS) return c;
    uint fx = uint(fmod(p.x, CELL_W) / DOT), fy = uint(fmod(p.y, LINE_H) / DOT);
    if (fx > 2u || fy > 4u) return c;
    uint ch = char_at(row, col);
    uint glyph = (ch >= 32u && ch < 96u) ? FONT[clamp(ch, 32u, 95u) - 32u] : 0u;
    bool lit = ((glyph >> (fy * 3u + fx)) & 1u) != 0u;
    return lit ? float3(1.0, 1.0, 1.0) : c;
}
// The scene at `uv`, sharpened by `sharp`: each of the four neighbours a texel
// away is weighed against the middle, less where they span much of the range
// already (after AMD FidelityFX CAS).
float3 scene_at(float2 uv) {
    float3 c = scene.SampleLevel(smooth_, uv, 0).rgb;
    if (sharp <= 0.0) return c;
    uint width, height;
    scene.GetDimensions(width, height);
    float2 t = 1.0 / float2(max(width, 1u), max(height, 1u));
    float3 n = scene.SampleLevel(smooth_, uv + float2(0.0, -t.y), 0).rgb;
    float3 s = scene.SampleLevel(smooth_, uv + float2(0.0, t.y), 0).rgb;
    float3 e = scene.SampleLevel(smooth_, uv + float2(t.x, 0.0), 0).rgb;
    float3 w = scene.SampleLevel(smooth_, uv + float2(-t.x, 0.0), 0).rgb;
    float3 lo = min(c, min(min(n, s), min(e, w)));
    float3 hi = max(c, max(max(n, s), max(e, w)));
    float3 amp = sqrt(saturate(min(lo, 1.0 - hi) / max(hi, 1.0 / 1024.0)));
    float3 weight = amp * (-1.0 / lerp(8.0, 5.0, saturate(sharp)));
    return saturate((c + (n + s + e + w) * weight) / (1.0 + 4.0 * weight));
}
[RootSignature(RS)]
float4 ps(V v) : SV_Target {
    float3 s = scene_at(v.uv);
    float4 o = over.SampleLevel(smooth_, v.uv, 0);
    return float4(numbers(v.at.xy, saturate(o.rgb + s * (1 - saturate(o.a)))), 1);
}
[RootSignature(RS)]
float4 ps_plane(V v) : SV_Target {
    return scene.SampleLevel(smooth_, v.uv, 0);
}
"#;

pub(crate) struct Composer {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    views: Vec<ID3D12DescriptorHeap>,
    step: u32,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Composer {}
// SAFETY: as above.
unsafe impl Sync for Composer {}

/// How much the scene is sharpened (`VICTORY_SHARPEN`, 0 to 1; 0 unless
/// given; [`crate::live`] while the title runs).
pub(crate) fn sharpness() -> f32 {
    static START: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let start = *START.get_or_init(|| {
        let sharp = std::env::var("VICTORY_SHARPEN")
            .ok()
            .and_then(|v| v.trim().replace(',', ".").parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map_or(0.0, |v| v.clamp(0.0, 1.0));
        tracing::info!(sharp, "the scene is sharpened on the way to the screen (VICTORY_SHARPEN, 0: not)");
        sharp
    });
    crate::live::value("VICTORY_SHARPEN").map_or(start, |v| v.clamp(0.0, 1.0))
}

/// Whether the overlay is shown over the picture (`VICTORY_FPS=1`;
/// [`crate::live`] while the title runs).
fn numbers_shown() -> bool {
    static START: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let start = *START.get_or_init(|| crate::switch::on("VICTORY_FPS"));
    crate::live::value("VICTORY_FPS").map_or(start, |v| v >= 0.5)
}

/// From the frame-rate line once a second (`host.rs`): the submitting
/// thread's preparing per frame (ms) and the card's busy share (percent),
/// as `f32` bits; `u32::MAX` while not known.
static FRAME_STATS: [std::sync::atomic::AtomicU32; 2] =
    [const { std::sync::atomic::AtomicU32::new(u32::MAX) }; 2];

/// Notes what the frame-rate line found, for the overlay.
pub(crate) fn note_frame_stats(preparing_ms: f64, busy_percent: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    FRAME_STATS[0].store((preparing_ms as f32).to_bits(), Relaxed);
    FRAME_STATS[1].store((busy_percent as f32).to_bits(), Relaxed);
}

/// Characters a line of the overlay (the shader's `TEXT_COLS`) and lines.
const TEXT_COLS: usize = 24;
const TEXT_ROWS: usize = 7;

/// The overlay's lines: as bytes for the shader (four a word), the longest
/// line's length and the number of lines.
#[derive(Clone, Copy)]
struct Text {
    words: [u32; TEXT_COLS * TEXT_ROWS / 4],
    wide: u32,
    rows: u32,
}

impl Text {
    const EMPTY: Text = Text { words: [0; TEXT_COLS * TEXT_ROWS / 4], wide: 0, rows: 0 };

    /// Lines in capitals, figures and ` %-./:`; anything else shows as a
    /// space, and what does not fit is left out.
    fn of(lines: &[String]) -> Text {
        let mut t = Text::EMPTY;
        for (row, line) in lines.iter().take(TEXT_ROWS).enumerate() {
            let line = line.trim_end();
            let mut n = 0;
            for (col, b) in line.bytes().take(TEXT_COLS).enumerate() {
                let b = b.to_ascii_uppercase();
                let i = row * TEXT_COLS + col;
                t.words[i / 4] |= u32::from(b) << ((i % 4) * 8);
                n = col + 1;
            }
            t.wide = t.wide.max(n as u32);
            t.rows = row as u32 + 1;
        }
        t
    }
}

/// Frames presented through the compositor, half a second at a time: the
/// window's start and its frames, the process's processor time at its
/// start (microseconds), and the overlay's lines made at its end.
struct Rate {
    began: Option<std::time::Instant>,
    frames: u32,
    processor: u64,
    text: Text,
}

static RATE: std::sync::Mutex<Rate> =
    std::sync::Mutex::new(Rate { began: None, frames: 0, processor: 0, text: Text::EMPTY });

/// The process's processor time so far (user and kernel), in microseconds.
fn processor_us() -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: our own process and four valid out pointers.
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) };
    let micros = |t: FILETIME| ((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) / 10;
    micros(user) + micros(kernel)
}

/// The processors the system has.
fn processors() -> u32 {
    static N: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
        // SAFETY: plain data the call fills in.
        let mut info: SYSTEM_INFO = unsafe { std::mem::zeroed() };
        // SAFETY: a valid out pointer.
        unsafe { GetSystemInfo(&mut info) };
        info.dwNumberOfProcessors.max(1)
    })
}

/// The PC's memory in use and in all, in bytes.
fn ram() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a valid structure with its length set.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return None;
    }
    Some((m.ullTotalPhys.saturating_sub(m.ullAvailPhys), m.ullTotalPhys))
}

/// The overlay's lines from what was measured: frame rate and frame time
/// (over the compositor's presents), the card's busy share and the
/// submitting thread's preparing per frame (the frame-rate line), the
/// process's share of all processors, the card's memory in use against the
/// budget the system gives us, and the PC's memory.
fn overlay_lines(fps: f32, frame_ms: f32, processor: f32, video: Option<[u64; 4]>, ram: Option<(u64, u64)>) -> Vec<String> {
    use std::sync::atomic::Ordering::Relaxed;
    let stat = |i: usize| {
        let bits = FRAME_STATS[i].load(Relaxed);
        (bits != u32::MAX).then_some(f32::from_bits(bits))
    };
    let gb = |bytes: u64| bytes as f64 / f64::from(1u32 << 30);
    let mut lines = vec![format!("FPS   {fps:6.1}"), format!("FRAME {frame_ms:6.1} MS")];
    lines.push(match stat(1) {
        Some(busy) => format!("GPU   {busy:6.0} %"),
        None => "GPU        - %".into(),
    });
    lines.push(format!("CPU   {processor:6.0} %"));
    if let Some(prep) = stat(0) {
        lines.push(format!("PREP  {prep:6.1} MS"));
    }
    if let Some([budget, used, ..]) = video {
        lines.push(format!("VRAM  {:6.1} / {:.1} GB", gb(used), gb(budget)));
    }
    if let Some((used, all)) = ram {
        lines.push(format!("RAM   {:6.1} / {:.1} GB", gb(used), gb(all)));
    }
    lines
}

/// A frame is presented: the overlay's lines to show (made anew each half
/// second, and only while it is shown).
fn rate(host: &Host, shown: bool) -> Text {
    let now = std::time::Instant::now();
    let mut r = RATE.lock().unwrap_or_else(|e| e.into_inner());
    let began = match r.began {
        Some(began) => began,
        None => {
            r.began = Some(now);
            r.processor = processor_us();
            now
        }
    };
    r.frames += 1;
    let took = now.duration_since(began).as_secs_f32();
    if took >= 0.5 {
        let frames = r.frames.saturating_sub(1).max(1) as f32;
        let processor = processor_us();
        let share = processor.saturating_sub(r.processor) as f32 / 1e4 / took / processors() as f32;
        r.text = if shown {
            Text::of(&overlay_lines(frames / took, took * 1000.0 / frames, share.min(100.0), host.video_memory(), ram()))
        } else {
            Text::EMPTY
        };
        r.began = Some(now);
        r.frames = 1;
        r.processor = processor;
    }
    r.text
}

fn compile(entry: PCSTR, target: PCSTR) -> windows::core::Result<ID3DBlob> {
    let mut code: Option<ID3DBlob> = None;
    let source = SOURCE;
    // SAFETY: the source and names live through the call; the out pointer is
    // ours.
    unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            s!("compose"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            None,
        )?;
    }
    code.ok_or_else(windows::core::Error::empty)
}

impl Composer {
    pub(crate) fn new(host: &Host, format: DXGI_FORMAT) -> windows::core::Result<Self> {
        Self::with_pixel(host, format, s!("ps"))
    }

    pub(crate) fn single_plane(host: &Host, format: DXGI_FORMAT) -> windows::core::Result<Self> {
        Self::with_pixel(host, format, s!("ps_plane"))
    }

    fn with_pixel(host: &Host, format: DXGI_FORMAT, pixel: PCSTR) -> windows::core::Result<Self> {
        let (vs, ps) = (
            compile(s!("vs"), s!("vs_5_1"))?,
            compile(pixel, s!("ps_5_1"))?,
        );
        // SAFETY: the blobs' own bytes, alive through the calls.
        unsafe {
            let bytes = |b: &ID3DBlob| {
                std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize())
            };
            let device = &host.device;
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes(&vs))?;
            let code = |b: &ID3DBlob| D3D12_SHADER_BYTECODE {
                pShaderBytecode: b.GetBufferPointer(),
                BytecodeLength: b.GetBufferSize(),
            };
            let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                VS: code(&vs),
                PS: code(&ps),
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                ..Default::default()
            };
            desc.RTVFormats[0] = format;
            desc.BlendState.RenderTarget[0].RenderTargetWriteMask =
                D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
            let pso = device.CreateGraphicsPipelineState(&desc)?;
            Ok(Composer {
                root,
                pso,
                views: Vec::new(),
                step: device
                    .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
            })
        }
    }

    /// Each presenter command-list slot owns its own pair of SRVs. The swap
    /// chain may have several outstanding presents; the slot is selected by
    /// the completion fence, and its descriptors are only overwritten on reuse.
    pub(crate) fn record(
        &mut self,
        host: &Host,
        slot: usize,
        list: &ID3D12GraphicsCommandList,
        planes: [(&ID3D12Resource, DXGI_FORMAT); 2],
        back: &ID3D12Resource,
        (width, height): (u32, u32),
    ) -> windows::core::Result<()> {
        while self.views.len() <= slot {
            let heap = unsafe {
                host.device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                        NumDescriptors: 2,
                        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        NodeMask: 0,
                    })?
            };
            self.views.push(heap);
        }
        let views = &self.views[slot];
        // SAFETY: an open list; the views are made in slots no frame in flight
        // reads; live textures.
        unsafe {
            let (cpu, gpu) = (
                views.GetCPUDescriptorHandleForHeapStart(),
                views.GetGPUDescriptorHandleForHeapStart(),
            );
            for (i, plane) in planes.iter().enumerate() {
                let at = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: cpu.ptr + (i * self.step as usize),
                };
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: plane.1,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV {
                            MipLevels: 1,
                            ..Default::default()
                        },
                    },
                };
                host.device
                    .CreateShaderResourceView(Some(plane.0), Some(&desc), at);
            }
            let rtv = host.rtv(Some(back), None);
            list.OMSetRenderTargets(1, Some(&rtv), false, None);
            list.SetDescriptorHeaps(&[Some(views.clone())]);
            list.SetGraphicsRootSignature(&self.root);
            list.SetPipelineState(&self.pso);
            list.SetGraphicsRootDescriptorTable(0, gpu);
            let shown = numbers_shown();
            let text = rate(host, shown);
            // As the shader's `Look` (48 words: four and eleven of four).
            let mut look = [0u32; 48];
            look[..4].copy_from_slice(&[sharpness().to_bits(), u32::from(shown), text.wide, text.rows]);
            look[4..4 + text.words.len()].copy_from_slice(&text.words);
            list.SetGraphicsRoot32BitConstants(1, look.len() as u32, look.as_ptr().cast(), 0);
            list.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            );
            list.RSSetViewports(&[D3D12_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]);
            list.RSSetScissorRects(&[windows::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            }]);
            list.DrawInstanced(3, 1, 0, 0);
        }
        Ok(())
    }
}

/// Select a legal float-sampled view of a display plane, preserving a typed
/// resource's format. Typeless resources use the corresponding display type.
pub(crate) fn view(d: &D3D12_RESOURCE_DESC) -> Option<DXGI_FORMAT> {
    if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D
        || d.DepthOrArraySize != 1
        || d.SampleDesc.Count != 1
        || d.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
    {
        return None;
    }
    match d.Format.0 {
        9 => Some(DXGI_FORMAT_R16G16B16A16_FLOAT),
        23 => Some(DXGI_FORMAT_R10G10B10A2_UNORM),
        27 => Some(DXGI_FORMAT_R8G8B8A8_UNORM),
        90 => Some(DXGI_FORMAT_B8G8R8A8_UNORM),
        10 | 11 | 13 | 24 | 26 | 28 | 29 | 31 | 67 | 87 | 91 => Some(d.Format),
        _ => None,
    }
}

#[cfg(test)]
mod compile_tests {
    use super::compile;
    use windows::core::s;

    /// The compositor's programs compile with the system's compiler: a
    /// program that does not is found here, not by a run that shows the
    /// scene without its interface.
    #[test]
    fn the_programs_compile() {
        for (entry, target) in [(s!("vs"), s!("vs_5_1")), (s!("ps"), s!("ps_5_1")), (s!("ps_plane"), s!("ps_5_1"))] {
            assert!(compile(entry, target).is_ok(), "a compositor program must compile");
        }
    }

    /// The overlay's lines fit its width, and its text holds them.
    #[test]
    fn the_overlay_lines_fit() {
        let video = Some([7_100 << 20, 6_200 << 20, 0, 0]);
        let ram = Some((10_100 << 20, 32_000 << 20));
        let before = super::overlay_lines(16.5, 60.6, 48.0, video, ram);
        super::note_frame_stats(46.6, 62.0);
        let after = super::overlay_lines(999.9, 999.9, 100.0, video, ram);
        for lines in [&before, &after] {
            assert!(lines.iter().all(|l| l.len() <= super::TEXT_COLS), "{lines:?}");
            assert!(lines.len() <= super::TEXT_ROWS, "{lines:?}");
            let text = super::Text::of(lines);
            assert_eq!(text.rows as usize, lines.len());
            assert_eq!(text.words[0] & 0xff, u32::from(b'F'));
        }
        assert!(after.iter().any(|l| l.starts_with("PREP")), "{after:?}");
    }
}

#[cfg(all(test, feature = "diagnostics"))]
mod tests {
    use super::*;

    #[test]
    fn composes_scaled_premultiplied_plane_on_gpu() {
        let Some(host) = crate::host::host() else {
            eprintln!("skipping display-plane readback: no D3D12 device");
            return;
        };
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let mut compositor = Composer::new(host, format).unwrap();
        let list = host.new_list().unwrap();
        let texture = |width: u64| -> ID3D12Resource {
            let mut resource = None;
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: width,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                ..Default::default()
            };
            unsafe {
                host.device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES {
                            Type: D3D12_HEAP_TYPE_DEFAULT,
                            ..Default::default()
                        },
                        D3D12_HEAP_FLAG_NONE,
                        &desc,
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                        None,
                        &mut resource,
                    )
                    .unwrap()
            };
            resource.unwrap()
        };
        // A half-red base at one resolution. The overlay at output resolution
        // contains transparent, half-opaque green and fully opaque blue pixels.
        let base = texture(1);
        let overlay = texture(3);
        let output = texture(3);
        let target = D3D12_RESOURCE_STATE_RENDER_TARGET;
        let read = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        let cmds = &list.list;
        unsafe {
            cmds.ClearRenderTargetView(host.rtv(Some(&base), None), &[0.5, 0.0, 0.0, 1.0], None);
            let overlay_rtv = host.rtv(Some(&overlay), None);
            let colors = [
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.5, 0.0, 0.5],
                [0.0, 0.0, 1.0, 1.0],
            ];
            for (i, color) in colors.iter().enumerate() {
                let rect = windows::Win32::Foundation::RECT {
                    left: i as i32,
                    right: i as i32 + 1,
                    top: 0,
                    bottom: 1,
                };
                cmds.ClearRenderTargetView(overlay_rtv, color, Some(&[rect]));
            }
            cmds.ResourceBarrier(&[
                crate::host::transition(&base, target, read),
                crate::host::transition(&overlay, target, read),
            ]);
            compositor
                .record(
                    host,
                    0,
                    cmds,
                    [(&base, format), (&overlay, format)],
                    &output,
                    (3, 1),
                )
                .unwrap();
            cmds.ResourceBarrier(&[crate::host::transition(
                &output,
                target,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            let (buffer, footprint) =
                crate::capture::read_back(&host.device, cmds, &output).unwrap();
            list.close();
            host.execute(&[&list]);
            host.device.GetDeviceRemovedReason().unwrap();
            let mut mapped = std::ptr::null_mut();
            buffer.Map(0, None, Some(&mut mapped)).unwrap();
            let start = mapped.cast::<u8>().add(footprint.Offset as usize);
            let pixels: [u8; 12] = std::slice::from_raw_parts(start, 12).try_into().unwrap();
            buffer.Unmap(0, None);
            for (actual, expected) in pixels
                .iter()
                .zip([128, 0, 0, 255, 64, 128, 0, 255, 0, 0, 255, 255])
            {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "unexpected composite {pixels:?}"
                );
            }
            eprintln!("D3D12 display-plane readback RGBA: {pixels:?}");
        }
    }
}
