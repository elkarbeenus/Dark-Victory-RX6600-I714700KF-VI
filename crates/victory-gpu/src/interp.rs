//! Frames made between the title's (`VICTORY_INTERP=3|4`, `LEONUESEN_FRAMEGEN=3|4`
//! in the launcher; off by default): three or four frames shown for each one
//! the title presents, made from its last two, evenly over its recent frame
//! time, about one frame behind it. FidelityFX's frame generation makes one
//! frame between two only, and AMD's later ones need RDNA 4.
//!
//! After LakuenRecomp's built-in frame interpolation (HookshotBuilder
//! `gpu/vk/vk_framegen.cpp` and its `fg_*.comp` programs, our own project),
//! on Direct3D 12:
//!   1. the presented picture is kept (the next one is drawn over the back
//!      buffer) and reduced to luma at a quarter of its size;
//!   2. block matching: a vector per 16x16 pixels within +-RADIUS quarter
//!      texels (`VICTORY_INTERP_RADIUS`, 12: 48 pixels; at 10 frames a second
//!      things move far between two), then a 3x3 median of them;
//!   3. each frame at time t blends the last picture moved back along t and
//!      the new one forward along 1 - t where those agree, the plain blend
//!      where the two pictures agree (the HUD, a wall), the nearer picture
//!      where no vector explains the change (a cut, a fade).
//!
//! The first made frame is presented in place of the title's at its own
//! present; a thread of ours ([`run`]) presents the others and then the
//! title's picture, each a step of the recent frame time later. A present of
//! the title's that comes sooner cuts the rest short ([`finish_pending`]):
//! its picture is shown at once.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::s;

use crate::host::transition;

const SOURCE: &str = r#"
#define RS "DescriptorTable(SRV(t0)), DescriptorTable(SRV(t1)), DescriptorTable(SRV(t2)), DescriptorTable(SRV(t3)), DescriptorTable(UAV(u0)), RootConstants(num32BitConstants=4, b0), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
Texture2D<float4> ta : register(t0);
Texture2D<float4> tb : register(t1);
Texture2D<float4> tc : register(t2);
// The title's overlay plane (HUD, minimap) with its alpha, drawn over every
// frame shown instead of moved with the picture (has_ui 1).
Texture2D<float4> tu : register(t3);
RWTexture2D<float4> dst : register(u0);
SamplerState lin : register(s0);
cbuffer K : register(b0) { float t; int radius; uint has_ui; float trust; };

// The overlay over a picture, as the compositor draws it (premultiplied).
float3 hud(int2 g, float3 c) {
    if (has_ui == 0) return c;
    float4 o = tu.Load(int3(g, 0));
    return saturate(o.rgb + c * (1.0 - saturate(o.a)));
}

// Nothing (alpha 0): the overlay plane FidelityFX's swap chain is given
// while ours draw the title's (what it draws over a frame then is nothing).
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void blank(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    dst[id.xy] = float4(0.0, 0.0, 0.0, 0.0);
}

// The title's picture with the overlay over it.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void overlay(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    dst[id.xy] = float4(hud(int2(id.xy), ta.Load(int3(id.xy, 0)).rgb), 1.0);
}

// A quarter-size luma of a picture (each texel the mean of 4x4 pixels).
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void luma(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    uint sw, sh;
    ta.GetDimensions(sw, sh);
    int2 s = int2(sw, sh) - 1;
    float sum = 0.0;
    [unroll] for (int y = 0; y < 4; y++)
        [unroll] for (int x = 0; x < 4; x++)
            sum += dot(ta.Load(int3(min(int2(id.xy) * 4 + int2(x, y), s), 0)).rgb, float3(0.299, 0.587, 0.114));
    dst[id.xy] = float4(sum / 16.0, 0.0, 0.0, 1.0);
}

// Block matching: a vector per 4x4 quarter-size texels (16x16 pixels).
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void flow(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    uint lw, lh;
    ta.GetDimensions(lw, lh);
    int2 lm = int2(lw, lh) - 1;
    int2 c = int2(id.xy) * 4 + 2;
    float pa[64];
    [unroll] for (int i = 0; i < 64; i++)
        pa[i] = ta.Load(int3(clamp(c + int2(i % 8 - 4, i / 8 - 4), int2(0, 0), lm), 0)).r;
    float best = 1e9;
    int2 bv = int2(0, 0);
    for (int dy = -radius; dy <= radius; dy++) {
        for (int dx = -radius; dx <= radius; dx++) {
            float sad = 0.0;
            [unroll] for (int j = 0; j < 64; j++)
                sad += abs(pa[j] - tb.Load(int3(clamp(c + int2(j % 8 - 4 + dx, j / 8 - 4 + dy), int2(0, 0), lm), 0)).r);
            // (A vector must earn its length: flat haze and sky match anywhere.)
            float cost = sad + 0.12 * float(abs(dx) + abs(dy)) + ((dx != 0 || dy != 0) ? 0.6 : 0.0);
            if (cost < best) {
                best = cost;
                bv = int2(dx, dy);
            }
        }
    }
    dst[id.xy] = float4(float2(bv) * 4.0, best / 64.0, 1.0);
}

float med9(float v[9]) {
    // (The 5 smallest in order: the 5th is the median.)
    [unroll] for (int i = 0; i < 5; i++)
        [unroll] for (int j = i + 1; j < 9; j++)
            if (v[j] < v[i]) {
                float s = v[i];
                v[i] = v[j];
                v[j] = s;
            }
    return v[4];
}

// A 3x3 median of the vectors.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void median(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    int2 d = int2(dw, dh) - 1;
    float xs[9], ys[9];
    float e = 0.0;
    [unroll] for (int i = 0; i < 9; i++) {
        float4 f = ta.Load(int3(clamp(int2(id.xy) + int2(i % 3 - 1, i / 3 - 1), int2(0, 0), d), 0));
        xs[i] = f.x;
        ys[i] = f.y;
        e = max(e, f.z);
    }
    dst[id.xy] = float4(med9(xs), med9(ys), e, 1.0);
}

float gap(float3 x, float3 y) {
    float3 d = abs(x - y);
    return max(d.r, max(d.g, d.b));
}

float2 vec(int2 q, int2 fm) {
    return tc.Load(int3(clamp(q, int2(0, 0), fm), 0)).xy;
}

// The worst match (mean luma difference a texel) of the vectors around.
float miss(int2 q, int2 fm) {
    float e = 0.0;
    [unroll] for (int k = 0; k < 4; k++)
        e = max(e, tc.Load(int3(clamp(q + int2(k % 2, k / 2), int2(0, 0), fm), 0)).z);
    return e;
}

// A frame at time t between the last picture (ta) and the new one (tb).
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void synth(uint3 id : SV_DispatchThreadID) {
    uint dw, dh;
    dst.GetDimensions(dw, dh);
    if (id.x >= dw || id.y >= dh) return;
    int2 g = int2(id.xy);
    float3 a0 = ta.Load(int3(g, 0)).rgb;
    float3 b0 = tb.Load(int3(g, 0)).rgb;
    float3 still = lerp(a0, b0, t);
    float moved = smoothstep(0.03, 0.09, gap(a0, b0));
    if (moved <= 0.0) {
        dst[id.xy] = float4(hud(g, still), 1.0);
        return;
    }
    uint fw, fh;
    tc.GetDimensions(fw, fh);
    int2 fm = int2(fw, fh) - 1;
    float2 p = float2(g) + 0.5;
    float2 fp = p / 16.0 - 0.5;
    int2 i = int2(floor(fp));
    float2 w = fp - floor(fp);
    float2 v = lerp(lerp(vec(i, fm), vec(i + int2(1, 0), fm), w.x), lerp(vec(i + int2(0, 1), fm), vec(i + int2(1, 1), fm), w.x), w.y);
    float2 size = float2(dw, dh);
    float3 a = ta.SampleLevel(lin, (p - t * v) / size, 0.0).rgb;
    float3 b = tb.SampleLevel(lin, (p + (1.0 - t) * v) / size, 0.0).rgb;
    float agree = 1.0 - smoothstep(0.05, 0.16, gap(a, b));
    // Where the blocks found no match (glittering highlights, sparks, what
    // shows up or goes), the nearer picture as it is, not one moved by a
    // vector that fits nothing (trust 0: every vector is taken).
    if (trust > 0.0)
        agree *= 1.0 - smoothstep(trust, 1.5 * trust, miss(i, fm));
    float3 near = t <= 0.5 ? a0 : b0;
    dst[id.xy] = float4(hud(g, lerp(lerp(still, near, moved), lerp(a, b, t), moved * agree)), 1.0);
}
"#;

/// The programs' entry points, in [`Interp::pipelines`]' order.
const ENTRIES: [&str; 6] = ["luma", "flow", "median", "synth", "overlay", "blank"];

/// Whether our own frames take the title's overlay plane (HUD, minimap,
/// what loading screens and videos show there) and draw it over every frame
/// shown, FidelityFX's swap chain being given a plane with nothing in it
/// (`VICTORY_INTERP_UI=0`: the plane goes to FidelityFX's swap chain, and
/// the overlay came and went with every frame of ours, as in test.29 and
/// test.31).
///
/// Test.30 drew it so too, but told FidelityFX's swap chain of no plane at
/// all, and the frame rate fell. Its swap chain now goes on as with the
/// plane (test.29's way to the screen), and draws nothing over the frames.
pub(crate) fn takes_ui() -> bool {
    crate::toggled!("VICTORY_INTERP_UI")
}

/// Frames shown for each of the title's: 2 to 4 (`VICTORY_INTERP`), 0 when
/// off. From test.27 the F1 menu changes it while the title runs (the live
/// file's `VICTORY_INTERP`, [`crate::live`]).
pub(crate) fn multiplier() -> u32 {
    static START: OnceLock<u32> = OnceLock::new();
    let start = *START.get_or_init(|| {
        std::env::var("VICTORY_INTERP").ok().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0)
    });
    let n = crate::live::value("VICTORY_INTERP").map_or(start, |v| v.round().clamp(0.0, 8.0) as u32);
    if n >= 2 { n.min(4) } else { 0 }
}

/// Whether frames are made between the title's.
pub(crate) fn on() -> bool {
    multiplier() >= 2
}

/// The search radius in quarter-size texels (`VICTORY_INTERP_RADIUS`, 12).
fn radius() -> i32 {
    static R: OnceLock<i32> = OnceLock::new();
    *R.get_or_init(|| {
        std::env::var("VICTORY_INTERP_RADIUS").ok().and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(12).clamp(2, 32)
    })
}

/// Up to which mean luma difference a texel a block's vector is taken
/// (`VICTORY_INTERP_TRUST=<x>`, 0.08 is a start; 0, the default from
/// v0.9.0-test.34: every vector). Past it, up to half as much again, the made
/// frame turns to the nearer of the title's pictures: lights glittering in an
/// oven or an aquarium found no vector that fits, and were moved by the best
/// of the bad ones. On in test.33 (0.08), artefacts showed around the player's
/// character: the choice goes by blocks of 16 pixels.
fn trust() -> f32 {
    static T: OnceLock<f32> = OnceLock::new();
    *T.get_or_init(|| {
        std::env::var("VICTORY_INTERP_TRUST").ok().and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0).clamp(0.0, 1.0)
    })
}

/// Two presents of the title's further apart than this are not bridged
/// (loading, a hitch): the next picture is shown as it is.
const MOST_APART: Duration = Duration::from_millis(400);

/// The states our textures rest in between uses: read by programs and copies.
fn read_state() -> D3D12_RESOURCE_STATES {
    D3D12_RESOURCE_STATES(
        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0
            | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0
            | D3D12_RESOURCE_STATE_COPY_SOURCE.0,
    )
}

/// A D3D12 object handed to our thread.
struct Shared<T>(T);
// SAFETY: D3D12 objects are free-threaded.
unsafe impl<T> Send for Shared<T> {}
// SAFETY: as above.
unsafe impl<T> Sync for Shared<T> {}

/// Descriptor places in [`Interp::heap`].
mod slot {
    pub(super) const HIST_SRV: u32 = 0; // and 1
    pub(super) const LUMA_SRV: u32 = 2; // and 3
    pub(super) const FLOW_SRV: u32 = 4; // raw, then 5: median
    pub(super) const LUMA_UAV: u32 = 6; // and 7
    pub(super) const FLOW_UAV: u32 = 8; // and 9
    pub(super) const OUT_UAV: u32 = 10; // up to 12
    pub(super) const SHOWN_UAV: u32 = 13;
    pub(super) const UI_SRV: u32 = 14;
    pub(super) const BLANK_UAV: u32 = 15;
    pub(super) const ALL: u32 = 16;
}

/// The programs, the pictures kept and the made frames, for one size and
/// format of the swap chain's.
pub(crate) struct Interp {
    root: ID3D12RootSignature,
    pipelines: Vec<ID3D12PipelineState>,
    heap: ID3D12DescriptorHeap,
    step: u32,
    size: (u32, u32, DXGI_FORMAT),
    /// The title's last two pictures, at [`Interp::new_one`] and the other.
    hist: [ID3D12Resource; 2],
    luma: [ID3D12Resource; 2],
    /// The vectors, and their median.
    flow: [ID3D12Resource; 2],
    /// The made frames (one fewer than [`multiplier`]).
    out: Vec<ID3D12Resource>,
    /// The title's picture with the overlay over it, when there is one.
    shown: ID3D12Resource,
    new_one: usize,
    /// Whether the other picture is one to bridge from.
    have_last: bool,
    last_at: Option<Instant>,
    /// The title's recent frame time, in seconds.
    frame_time: f64,
}

// SAFETY: D3D12 objects are free-threaded; used under the presenter's lock.
unsafe impl Send for Interp {}

impl Interp {
    /// Whether this one is for a swap chain of this size and format.
    pub(crate) fn fits(&self, width: u32, height: u32, format: DXGI_FORMAT) -> bool {
        self.size == (width, height, format) && self.out.len() + 1 == multiplier().max(2) as usize
    }

    pub(crate) fn new(device: &ID3D12Device, width: u32, height: u32, format: DXGI_FORMAT) -> windows::core::Result<Self> {
        // (A typed store to BGRA8 is not something every card does.)
        if !matches!(format, DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R10G10B10A2_UNORM | DXGI_FORMAT_R16G16B16A16_FLOAT) {
            return Err(windows::core::Error::empty());
        }
        let n = multiplier().max(2);
        let (lw, lh) = (width.div_ceil(4), height.div_ceil(4));
        let (fw, fh) = (lw.div_ceil(4), lh.div_ceil(4));
        // SAFETY: plain object creations from live objects.
        unsafe {
            let mut root: Option<ID3D12RootSignature> = None;
            let mut pipelines = Vec::with_capacity(ENTRIES.len());
            for entry in ENTRIES {
                let name = std::ffi::CString::new(entry).map_err(|_| windows::core::Error::empty())?;
                let code = crate::host::compile(SOURCE, windows::core::PCSTR(name.as_ptr().cast()), s!("cs_5_1"))?;
                if root.is_none() {
                    root = Some(device.CreateRootSignature(0, &code)?);
                }
                let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                pipelines.push(device.CreateComputePipelineState(&desc)?);
            }
            let root = root.ok_or_else(windows::core::Error::empty)?;
            let texture = |w: u32, h: u32, format: DXGI_FORMAT, uav: bool| -> windows::core::Result<ID3D12Resource> {
                let mut made: Option<ID3D12Resource> = None;
                device.CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                    D3D12_HEAP_FLAG_NONE,
                    &D3D12_RESOURCE_DESC {
                        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                        Width: u64::from(w.max(1)),
                        Height: h.max(1),
                        DepthOrArraySize: 1,
                        MipLevels: 1,
                        Format: format,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
                        Flags: if uav { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE },
                        ..Default::default()
                    },
                    read_state(),
                    None,
                    &mut made,
                )?;
                made.ok_or_else(windows::core::Error::empty)
            };
            let hist = [texture(width, height, format, false)?, texture(width, height, format, false)?];
            let luma = [texture(lw, lh, DXGI_FORMAT_R16_FLOAT, true)?, texture(lw, lh, DXGI_FORMAT_R16_FLOAT, true)?];
            let flow = [
                texture(fw, fh, DXGI_FORMAT_R16G16B16A16_FLOAT, true)?,
                texture(fw, fh, DXGI_FORMAT_R16G16B16A16_FLOAT, true)?,
            ];
            let shown = texture(width, height, format, true)?;
            let mut out = Vec::new();
            for _ in 1..n {
                out.push(texture(width, height, format, true)?);
            }
            let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: slot::ALL,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
            let start = heap.GetCPUDescriptorHandleForHeapStart();
            let at = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start.ptr + (i * step) as usize };
            let srv = |r: &ID3D12Resource, format: DXGI_FORMAT, i: u32| {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: format,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                    },
                };
                device.CreateShaderResourceView(Some(r), Some(&desc), at(i));
            };
            let uav = |r: &ID3D12Resource, format: DXGI_FORMAT, i: u32| {
                let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                    Format: format,
                    ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                    Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 },
                    },
                };
                device.CreateUnorderedAccessView(r, None::<&ID3D12Resource>, Some(&desc), at(i));
            };
            for k in 0..2 {
                srv(&hist[k], format, slot::HIST_SRV + k as u32);
                srv(&luma[k], DXGI_FORMAT_R16_FLOAT, slot::LUMA_SRV + k as u32);
                srv(&flow[k], DXGI_FORMAT_R16G16B16A16_FLOAT, slot::FLOW_SRV + k as u32);
                uav(&luma[k], DXGI_FORMAT_R16_FLOAT, slot::LUMA_UAV + k as u32);
                uav(&flow[k], DXGI_FORMAT_R16G16B16A16_FLOAT, slot::FLOW_UAV + k as u32);
            }
            for (k, made) in out.iter().enumerate() {
                uav(made, format, slot::OUT_UAV + k as u32);
            }
            uav(&shown, format, slot::SHOWN_UAV);
            tracing::info!(
                width,
                height,
                format = format.0,
                frames = n,
                radius = radius(),
                "own frames in between ready (VICTORY_INTERP): {n} frames shown for each of the title's"
            );
            Ok(Interp {
                root,
                pipelines,
                heap,
                step,
                size: (width, height, format),
                hist,
                luma,
                flow,
                out,
                shown,
                new_one: 0,
                have_last: false,
                last_at: None,
                frame_time: 0.1,
            })
        }
    }

    /// Into `list`, after the title's picture was drawn into `back` (in the
    /// present state): the picture kept, its luma, and with a last picture
    /// to bridge from the vectors and the made frames, the first of them
    /// copied over `back` (in the present state again). Returns what our
    /// thread is to show after it, a step apart ([`hand_over`]).
    ///
    /// `ui`: the title's overlay plane drawn apart from the picture (in the
    /// common state; `back` then holds the picture without it): made frames
    /// are made from the picture alone and every frame shown gets the
    /// overlay as it is now. Moved with the picture, the minimap and the HUD
    /// broke up; left to FidelityFX's swap chain, they came and went with
    /// every frame of ours (test.29).
    ///
    /// `blank`: a plane of the swap chain's size and format (in the common
    /// state, with unordered access) to be made one with nothing in it, once
    /// ([`takes_ui`]); in the common state again after the list.
    pub(crate) fn record(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        ui: Option<&ID3D12Resource>,
        blank: Option<&ID3D12Resource>,
    ) -> Option<Later> {
        let now = Instant::now();
        let apart = self.last_at.map(|at| now.duration_since(at));
        self.last_at = Some(now);
        if let Some(apart) = apart.filter(|a| *a < MOST_APART) {
            self.frame_time = 0.7 * self.frame_time + 0.3 * apart.as_secs_f64();
        }
        let bridge = self.have_last && apart.is_some_and(|a| a < MOST_APART);
        let (new, last) = (self.new_one, 1 - self.new_one);
        let (width, height, _) = self.size;
        let n = self.out.len() + 1;
        let read = read_state();
        let gpu = |i: u32| {
            // SAFETY: our live heap.
            let start = unsafe { self.heap.GetGPUDescriptorHandleForHeapStart() };
            D3D12_GPU_DESCRIPTOR_HANDLE { ptr: start.ptr + u64::from(i * self.step) }
        };
        // SAFETY: an open list of the presenter's; our live objects, the
        // overlay plane and the swap chain's back buffer, in the states named.
        unsafe {
            let ui = ui.filter(|u| u.GetDesc().Format == self.size.2);
            if let Some(u) = ui {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: self.size.2,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                    },
                };
                let start = self.heap.GetCPUDescriptorHandleForHeapStart();
                let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start.ptr + (slot::UI_SRV * self.step) as usize };
                device.CreateShaderResourceView(Some(u), Some(&desc), at);
                list.ResourceBarrier(&[transition(u, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
            }
            let has_ui = u32::from(ui.is_some());
            let ui_slot = if ui.is_some() { slot::UI_SRV } else { slot::HIST_SRV + new as u32 };
            list.ResourceBarrier(&[
                transition(back, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE),
                transition(&self.hist[new], read, D3D12_RESOURCE_STATE_COPY_DEST),
            ]);
            list.CopyResource(&self.hist[new], back);
            list.ResourceBarrier(&[
                transition(&self.hist[new], D3D12_RESOURCE_STATE_COPY_DEST, read),
                transition(&self.luma[new], read, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
            ]);
            list.SetDescriptorHeaps(&[Some(self.heap.clone())]);
            list.SetComputeRootSignature(&self.root);
            let pass = |pipeline: usize, t: [u32; 3], u: u32, k: f32, groups: (u32, u32)| {
                list.SetPipelineState(&self.pipelines[pipeline]);
                for (i, &v) in t.iter().enumerate() {
                    list.SetComputeRootDescriptorTable(i as u32, gpu(v));
                }
                list.SetComputeRootDescriptorTable(3, gpu(ui_slot));
                list.SetComputeRootDescriptorTable(4, gpu(u));
                let words = [k.to_bits(), radius() as u32, has_ui, trust().to_bits()];
                list.SetComputeRoot32BitConstants(5, 4, words.as_ptr().cast(), 0);
                list.Dispatch(groups.0.div_ceil(8).max(1), groups.1.div_ceil(8).max(1), 1);
            };
            // The title's picture with the overlay over it into `shown`.
            let overlaid = |k: usize| {
                list.ResourceBarrier(&[transition(&self.shown, read, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                pass(4, [slot::HIST_SRV + k as u32; 3], slot::SHOWN_UAV, 0.0, (width, height));
                list.ResourceBarrier(&[transition(&self.shown, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, read)]);
            };
            let ui_done = || {
                if let Some(u) = ui {
                    list.ResourceBarrier(&[transition(u, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COMMON)]);
                }
            };
            let hist = |k: usize| slot::HIST_SRV + k as u32;
            if let Some(b) = blank.filter(|b| b.GetDesc().Format == self.size.2) {
                let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                    Format: self.size.2,
                    ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                    Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 },
                    },
                };
                let start = self.heap.GetCPUDescriptorHandleForHeapStart();
                let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start.ptr + (slot::BLANK_UAV * self.step) as usize };
                device.CreateUnorderedAccessView(b, None::<&ID3D12Resource>, Some(&desc), at);
                list.ResourceBarrier(&[transition(b, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                let d = b.GetDesc();
                pass(5, [hist(new); 3], slot::BLANK_UAV, 0.0, (d.Width as u32, d.Height));
                list.ResourceBarrier(&[transition(b, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COMMON)]);
            }
            let (lw, lh) = (width.div_ceil(4), height.div_ceil(4));
            pass(0, [hist(new); 3], slot::LUMA_UAV + new as u32, 0.0, (lw, lh));
            list.ResourceBarrier(&[transition(&self.luma[new], D3D12_RESOURCE_STATE_UNORDERED_ACCESS, read)]);
            self.have_last = true;
            self.new_one = last;
            if !bridge {
                if ui.is_some() {
                    overlaid(new);
                    list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST)]);
                    list.CopyResource(back, &self.shown);
                    list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT)]);
                } else {
                    list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT)]);
                }
                ui_done();
                return None;
            }
            let (fw, fh) = (lw.div_ceil(4), lh.div_ceil(4));
            let luma = |k: usize| slot::LUMA_SRV + k as u32;
            list.ResourceBarrier(&[transition(&self.flow[0], read, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
            pass(1, [luma(last), luma(new), luma(new)], slot::FLOW_UAV, 0.0, (fw, fh));
            list.ResourceBarrier(&[
                transition(&self.flow[0], D3D12_RESOURCE_STATE_UNORDERED_ACCESS, read),
                transition(&self.flow[1], read, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
            ]);
            pass(2, [slot::FLOW_SRV; 3], slot::FLOW_UAV + 1, 0.0, (fw, fh));
            let mut to_write: Vec<D3D12_RESOURCE_BARRIER> =
                vec![transition(&self.flow[1], D3D12_RESOURCE_STATE_UNORDERED_ACCESS, read)];
            to_write.extend(self.out.iter().map(|o| transition(o, read, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)));
            list.ResourceBarrier(&to_write);
            for k in 0..self.out.len() {
                let t = (k + 1) as f32 / n as f32;
                pass(3, [hist(last), hist(new), slot::FLOW_SRV + 1], slot::OUT_UAV + k as u32, t, (width, height));
            }
            let mut written: Vec<D3D12_RESOURCE_BARRIER> =
                self.out.iter().map(|o| transition(o, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, read)).collect();
            written.push(transition(back, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST));
            list.ResourceBarrier(&written);
            list.CopyResource(back, &self.out[0]);
            list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT)]);
            if ui.is_some() {
                overlaid(new);
            }
            ui_done();
        }
        let mut sources: Vec<Shared<ID3D12Resource>> = self.out[1..].iter().map(|o| Shared(o.clone())).collect();
        sources.push(Shared(if ui.is_some() { self.shown.clone() } else { self.hist[new].clone() }));
        Some(Later {
            sources,
            step: Duration::from_secs_f64(self.frame_time / n as f64),
            start: now,
        })
    }
}

/// What our thread shows after a present of the title's: the made frames
/// left and then the title's picture, `step` apart from `start`.
pub(crate) struct Later {
    sources: Vec<Shared<ID3D12Resource>>,
    step: Duration,
    start: Instant,
}

/// Our thread's work and the GPU work it last sent.
struct Shower {
    job: Mutex<Option<Later>>,
    wake: Condvar,
    hurry: AtomicBool,
    sent: Mutex<Option<(Shared<ID3D12Fence>, u64)>>,
}

static SHOWER: OnceLock<Shower> = OnceLock::new();

fn shower() -> &'static Shower {
    SHOWER.get_or_init(|| {
        if let Err(e) = std::thread::Builder::new().name("victory-interp".into()).spawn(run) {
            tracing::warn!(error = %e, "no thread for the frames in between");
        }
        Shower { job: Mutex::new(None), wake: Condvar::new(), hurry: AtomicBool::new(false), sent: Mutex::new(None) }
    })
}

/// Gives our thread what to show after the present just made.
pub(crate) fn hand_over(later: Later) {
    let s = shower();
    *s.job.lock().unwrap_or_else(|e| e.into_inner()) = Some(later);
    s.wake.notify_all();
}

/// Before a present of the title's: what our thread still has to show is
/// shown now (the title's picture; made frames not yet due are left out),
/// and waited for. Called without the presenter's lock (our thread takes it).
pub(crate) fn finish_pending() {
    let Some(s) = SHOWER.get() else { return };
    let mut job = s.job.lock().unwrap_or_else(|e| e.into_inner());
    if job.is_none() {
        return;
    }
    s.hurry.store(true, Ordering::Release);
    s.wake.notify_all();
    while job.is_some() {
        job = s.wake.wait(job).unwrap_or_else(|e| e.into_inner());
    }
    s.hurry.store(false, Ordering::Release);
}

/// Waits until the card has run what our thread sent (before the swap
/// chain's buffers are made again).
pub(crate) fn wait_idle() {
    let Some(s) = SHOWER.get() else { return };
    let sent = s.sent.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((fence, value)) = sent.as_ref() {
        // SAFETY: a live fence; a null event blocks until the value is reached.
        unsafe {
            if fence.0.GetCompletedValue() < *value {
                let _ = fence.0.SetEventOnCompletion(*value, HANDLE::default());
            }
        }
    }
}

/// A list of our thread's and the value its last use was signalled with.
struct Slot {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    value: u64,
}

/// Our thread's fence, event and lists.
fn thread_objects(device: &ID3D12Device) -> windows::core::Result<(ID3D12Fence, HANDLE, Vec<Slot>)> {
    // SAFETY: plain object creations.
    unsafe {
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let event = CreateEventW(None, false, false, None)?;
        let mut slots = Vec::new();
        for _ in 0..4 {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
            list.Close()?;
            slots.push(Slot { allocator, list, value: 0 });
        }
        Ok((fence, event, slots))
    }
}

/// Our thread: shows what [`hand_over`] gave it, each at its time.
fn run() {
    let Some(host) = (0..600).find_map(|_| {
        let h = crate::host::host();
        if h.is_none() {
            std::thread::sleep(Duration::from_millis(50));
        }
        h
    }) else {
        return;
    };
    let (fence, event, mut slots) = match thread_objects(&host.device) {
        Ok(m) => m,
        Err(e) => {
            tracing::warn!(error = %e, "the frames in between cannot be shown");
            return;
        }
    };
    let Some(s) = SHOWER.get() else { return };
    let (mut value, mut next, mut shown) = (0u64, 0usize, [0u64; 2]);
    let mut noted = Instant::now();
    loop {
        let (sources, step, start) = {
            let mut job = s.job.lock().unwrap_or_else(|e| e.into_inner());
            while job.is_none() {
                job = s.wake.wait(job).unwrap_or_else(|e| e.into_inner());
            }
            let Some(j) = job.as_ref() else { continue };
            (j.sources.iter().map(|r| r.0.clone()).collect::<Vec<_>>(), j.step, j.start)
        };
        for (k, source) in sources.iter().enumerate() {
            let last = k + 1 == sources.len();
            let due = start + step * (k as u32 + 1);
            {
                let mut job = s.job.lock().unwrap_or_else(|e| e.into_inner());
                while !s.hurry.load(Ordering::Acquire) {
                    let now = Instant::now();
                    if now >= due {
                        break;
                    }
                    job = s.wake.wait_timeout(job, due - now).unwrap_or_else(|e| e.into_inner()).0;
                }
            }
            if !last && s.hurry.load(Ordering::Acquire) {
                shown[1] += 1;
                continue;
            }
            let count = slots.len();
            let slot = &mut slots[next];
            next = (next + 1) % count;
            // SAFETY: our fence and event; the slot's list ran when the fence
            // reached its value.
            unsafe {
                if fence.GetCompletedValue() < slot.value && fence.SetEventOnCompletion(slot.value, event).is_ok() {
                    WaitForSingleObject(event, INFINITE);
                }
            }
            value += 1;
            if host.interp_show(source, &slot.allocator, &slot.list, &fence, value) {
                slot.value = value;
                shown[0] += 1;
                *s.sent.lock().unwrap_or_else(|e| e.into_inner()) = Some((Shared(fence.clone()), value));
            }
        }
        *s.job.lock().unwrap_or_else(|e| e.into_inner()) = None;
        s.wake.notify_all();
        if noted.elapsed() >= Duration::from_secs(10) {
            tracing::info!(
                "own frames in between, last 10 s: {} shown by our thread, {} left out (the title's next picture came first)",
                shown[0],
                shown[1]
            );
            shown = [0; 2];
            noted = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    /// The programs compile with the system's compiler.
    #[test]
    fn the_programs_compile() {
        for entry in super::ENTRIES {
            let name = std::ffi::CString::new(entry).unwrap();
            let code = crate::host::compile(
                super::SOURCE,
                windows::core::PCSTR(name.as_ptr().cast()),
                windows::core::s!("cs_5_1"),
            );
            assert!(code.is_ok(), "{entry} must compile: {:?}", code.err());
        }
    }
}
