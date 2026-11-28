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
//! On top, the frame rate and the frame time (`VICTORY_FPS=1`, also while the
//! title runs, [`crate::live`]): white figures on a dark box in the upper
//! left corner, in a font of 3x5 dots drawn by the same pass.

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, s};

use crate::host::Host;

const SOURCE: &str = r#"
#define RS "DescriptorTable(SRV(t0, numDescriptors=2), visibility=SHADER_VISIBILITY_PIXEL), RootConstants(num32BitConstants=4, b0, visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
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
cbuffer Look : register(b0) { float sharp; float fps; float frame_ms; uint show; };
// Figures and a few letters of 3x5 dots, a bit a dot from the top left,
// row by row: 0-9, F, P, S, M, the point and the space.
static const uint GLYPHS[16] = {
    31599, 29850, 29671, 31207, 18925, 31183, 31695, 18727,
    31727, 31215, 4815, 5103, 31183, 23421, 8192, 0
};
// The character at column `col` of line `line`: "FPS" and the frame rate,
// "MS" and the frame time, each with one decimal.
uint glyph_at(uint row, uint col) {
    if (col < 4) {
        if (row == 0) return col == 0 ? 10 : col == 1 ? 11 : col == 2 ? 12 : 15;
        return col == 0 ? 13 : col == 1 ? 12 : 15;
    }
    float v = row == 0 ? fps : frame_ms;
    uint n = uint(clamp(v, 0.0, 999.9) * 10.0 + 0.5);
    uint h = (n / 1000) % 10, t = (n / 100) % 10, o = (n / 10) % 10, d = n % 10;
    if (col == 4) return h == 0 ? 15 : h;
    if (col == 5) return (h == 0 && t == 0) ? 15 : t;
    if (col == 6) return o;
    if (col == 7) return 14;
    return d;
}
// The numbers over the picture at pixel `at`: a dark box, white dots.
float3 numbers(float2 at, float3 c) {
    if (show == 0) return c;
    const float DOT = 4.0, CELL_W = 16.0, LINE_H = 28.0;
    float2 lo = float2(14.0, 14.0), hi = float2(14.0 + 9.0 * CELL_W + 16.0, 14.0 + 2.0 * LINE_H + 10.0);
    if (any(at < lo) || any(at >= hi)) return c;
    c *= 0.3;
    float2 p = at - float2(22.0, 20.0);
    if (p.x < 0.0 || p.y < 0.0) return c;
    uint row = uint(p.y / LINE_H), col = uint(p.x / CELL_W);
    if (row > 1 || col > 8) return c;
    uint fx = uint(fmod(p.x, CELL_W) / DOT), fy = uint(fmod(p.y, LINE_H) / DOT);
    if (fx > 2 || fy > 4) return c;
    bool lit = ((GLYPHS[glyph_at(row, col)] >> (fy * 3 + fx)) & 1u) != 0u;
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

/// Whether the frame rate is shown over the picture (`VICTORY_FPS=1`;
/// [`crate::live`] while the title runs).
fn numbers_shown() -> bool {
    static START: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let start = *START.get_or_init(|| crate::switch::on("VICTORY_FPS"));
    crate::live::value("VICTORY_FPS").map_or(start, |v| v >= 0.5)
}

/// Frames presented through the compositor, half a second at a time: the
/// window's start, its frames, and the last rate and frame time.
struct Rate {
    began: Option<std::time::Instant>,
    frames: u32,
    shown: (f32, f32),
}

static RATE: std::sync::Mutex<Rate> = std::sync::Mutex::new(Rate { began: None, frames: 0, shown: (0.0, 0.0) });

/// A frame is presented: the frame rate and frame time to show.
fn rate() -> (f32, f32) {
    let now = std::time::Instant::now();
    let mut r = RATE.lock().unwrap_or_else(|e| e.into_inner());
    let began = *r.began.get_or_insert(now);
    r.frames += 1;
    let took = now.duration_since(began).as_secs_f32();
    if took >= 0.5 {
        let frames = r.frames.saturating_sub(1).max(1) as f32;
        r.shown = (frames / took, took * 1000.0 / frames);
        r.began = Some(now);
        r.frames = 1;
    }
    r.shown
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
            let (fps, frame_ms) = rate();
            let look = [sharpness().to_bits(), fps.to_bits(), frame_ms.to_bits(), u32::from(numbers_shown())];
            list.SetGraphicsRoot32BitConstants(1, 4, look.as_ptr().cast(), 0);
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
