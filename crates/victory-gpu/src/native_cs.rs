//! 6600xt prototype, step 2b (`docs/NATIVE-ISA.md`): the title's own compute
//! code on the card, unchanged but for same-length replacements
//! (`victory_shader::rdna2`), instead of its translation.
//!
//! With `VICTORY_NATIVE_CS=1` (default off) a dispatch of a program that only
//! reads buffers goes this way:
//!
//! - its pipeline: a `VNAT` blob (version 1, `COMPUTE_PGM_RSRC1`,
//!   `COMPUTE_PGM_RSRC2`, numthreads, wave64, VGPRs, code dwords, code) as
//!   the compute bytecode; the patched vkd3d-proton and RADV run the code as
//!   it is (`patches/vkd3d.patch`, `patches/mesa.patch`), its user SGPRs
//!   taken from 16 root constants;
//! - its user SGPRs, as the console fills them from the root arguments:
//!   constants as they are, a root view's 64-bit title address, and for a
//!   descriptor table a **shadow table** below 4 GiB (the code takes a
//!   table's high half as 0) with the same 32-byte slots, each buffer view
//!   of the title's table as a GFX10 buffer descriptor (the emulator's
//!   heaps hold tags of its own, not hardware descriptors).
//!
//! Anything this cannot do (an image or sampler, a heap-indexing program,
//! memory the card cannot reach at the title's address, no identity arena)
//! leaves the dispatch to the translation.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use victory_shader::native::StageIo;
use victory_shader::{NativeProgram, ResourceType, RootType};
use windows::Win32::Graphics::Direct3D12::*;

use crate::descriptor::host::{BufferShape, buffer_shape};
use crate::host::HostList;

/// `COMPUTE_PGM_RSRC1` the programs' records do not hold (the console sets
/// it at dispatch): fp32 denormals flushed, fp16/64 kept (FLOAT_MODE 0xC0),
/// DX10 clamp, WGP mode, memory ordered. Programs set rounding and denormals
/// they need otherwise themselves (`s_setreg_imm32`).
const RSRC1: u32 = 0xC0 << 12 | 1 << 21 | 1 << 29 | 1 << 30;
const MAGIC: u32 = 0x5441_4E56;
const MAX_USER_SGPRS: u32 = 14;
/// Shadow tables, written round: 64 MiB, far more than the frames in
/// flight record (a table is at most a few hundred bytes).
const RING_BYTES: usize = 64 << 20;
const SLOT: u64 = 32;

/// Where the card sees title memory `at` (`len` bytes): its mirror's
/// address, the mirror made if there is none yet.
fn card(at: u64, len: u64) -> Option<u64> {
    crate::um::gpu_at(at, len).or_else(|| {
        let (buffer, offset) = crate::um::mirror_at(at, len)?;
        // SAFETY: a live buffer.
        Some(unsafe { buffer.GetGPUVirtualAddress() } + offset)
    })
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VICTORY_NATIVE_CS").as_deref() == Ok("1");
        if on {
            tracing::info!(
                "native compute (6600xt prototype) on: buffer-only programs run their own code"
            );
        }
        on
    })
}

/// Whether vkd3d-proton's descriptor heaps hold the card's own descriptors
/// (embedded descriptors: 64-byte view slots, an image's 8 dwords first,
/// and 16-byte sampler slots, as on RDNA2 - seen in test.4), so a shadow
/// table can take an image's or sampler's bytes over (step 2c). Else only
/// buffer-only programs run natively.
pub(crate) fn hardware_heaps() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if !on() || std::env::var("VICTORY_NATIVE_CS_IMAGES").as_deref() == Ok("0") {
            return false;
        }
        let Some(host) = crate::host::host() else {
            return false;
        };
        // SAFETY: plain queries.
        let (views, samplers) = unsafe {
            (
                host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
                host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER),
            )
        };
        let fits = views == 64 && samplers == 16;
        tracing::info!(
            views,
            samplers,
            fits,
            "native compute: images and samplers from the host heaps' own descriptors"
        );
        fits
    })
}

/// A program's native form, made on first use.
pub(crate) struct Native {
    program: NativeProgram,
    pso: OnceLock<Option<ID3D12PipelineState>>,
    /// It reads images or samplers through tables: the translation's table
    /// pass makes them ready first (`draw.rs`).
    pub(crate) images: bool,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Native {}
// SAFETY: as above.
unsafe impl Sync for Native {}

/// The native form of a compute program this prototype can run, or why not.
pub(crate) fn native(program: &NativeProgram) -> Result<Native, &'static str> {
    let StageIo::Cs(cs) = &program.io else {
        return Err("not a compute program");
    };
    let user_sgprs = cs.rsrc2 >> 1 & 0x1F;
    if cs.rsrc2 & 1 != 0 {
        return Err("scratch");
    }
    if user_sgprs > MAX_USER_SGPRS {
        return Err("more than 14 user SGPRs");
    }
    if cs.threads.iter().any(|&n| n == 0) || cs.threads.iter().product::<u32>() > 1024 {
        return Err("thread-group size");
    }
    for p in &program.layout {
        match p.root {
            RootType::Constants | RootType::Descriptor | RootType::Table => {
                if u32::from(p.user_data) + p.sgprs > user_sgprs {
                    return Err("a parameter outside the user SGPRs (spilled)");
                }
            }
            RootType::ImmediateSampler if p.sgprs == 0 => {}
            _ => return Err("a heap or another root type"),
        }
    }
    let mut images = false;
    for u in &program.used {
        match (u.kind, u.root) {
            (ResourceType::Sampler, RootType::Table) if u.dwords == 4 => {
                if !hardware_heaps() {
                    return Err("a sampler");
                }
                images = true;
            }
            (ResourceType::Sampler, _) => return Err("a sampler of another root type"),
            (_, RootType::Table) if u.dwords == 8 => {
                if !hardware_heaps() {
                    return Err("an image");
                }
                images = true;
            }
            (_, RootType::Table) if u.dwords != 4 => return Err("a table entry of another size"),
            (_, RootType::Table | RootType::Descriptor | RootType::Constants) => {}
            _ => return Err("a resource of another root type"),
        }
    }
    Ok(Native {
        program: program.clone(),
        pso: OnceLock::new(),
        images,
    })
}

/// Step 2c groundwork: logs the bytes vkd3d-proton wrote for a view at
/// `at` (a CPU descriptor handle), the first four times, with the heap's
/// descriptor sizes: whether its slots hold the card's own descriptors
/// (embedded descriptors, 64 bytes a slot on RDNA2) that a shadow table
/// could take over.
pub(crate) fn show_descriptor(at: usize, what: &'static str) {
    static SHOWN: AtomicUsize = AtomicUsize::new(0);
    if !on() || SHOWN.fetch_add(1, Ordering::Relaxed) >= 4 {
        return;
    }
    let Some(host) = crate::host::host() else {
        return;
    };
    // SAFETY: plain queries.
    let (views, samplers) = unsafe {
        (
            host.device
                .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
            host.device
                .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER),
        )
    };
    // vkd3d-proton keeps flags in a handle's low bits; slots are 32-byte
    // aligned.
    let base = at & !31;
    let len = views.clamp(32, 64) as usize / 4;
    // SAFETY: a slot just written, at least one increment long.
    let words = unsafe { std::slice::from_raw_parts(base as *const u32, len) };
    let hex: Vec<String> = words.iter().map(|w| format!("{w:08x}")).collect();
    tracing::info!(
        what,
        views,
        samplers,
        handle = format_args!("{at:#x}"),
        words = %hex.join(" "),
        "native compute: a host descriptor's bytes"
    );
}

/// Counts a compute program left to the translation at translating, by
/// why; logged at powers of two.
pub(crate) fn refused(why: &'static str) {
    static BY: Mutex<Option<HashMap<&'static str, u64>>> = Mutex::new(None);
    let mut by = BY.lock().unwrap_or_else(|e| e.into_inner());
    let n = by.get_or_insert_with(HashMap::new).entry(why).or_default();
    *n += 1;
    if n.is_power_of_two() {
        tracing::info!(
            why,
            programs = *n,
            "native compute: programs left to the translation"
        );
    }
}

/// The diagnostics' sample label of a translated dispatch: why it was not
/// native (`None`: the dispatch was left at its recording).
#[cfg(feature = "diagnostics")]
pub(crate) fn kept_label(why: Option<&'static str>) -> &'static str {
    static LABELS: Mutex<Option<HashMap<&'static str, &'static str>>> = Mutex::new(None);
    let why = why.unwrap_or("left at the dispatch");
    let mut labels = LABELS.lock().unwrap_or_else(|e| e.into_inner());
    labels
        .get_or_insert_with(HashMap::new)
        .entry(why)
        .or_insert_with(|| Box::leak(format!("game: compute kept ({why})").into_boxed_str()))
}

/// The `VNAT` blob of a program.
fn blob(program: &NativeProgram) -> Option<Vec<u8>> {
    let StageIo::Cs(cs) = &program.io else {
        return None;
    };
    let (mut code, _) = victory_shader::rdna2::patch(&program.code).ok()?;
    while code.len() % 4 != 0 {
        code.push(0);
    }
    let header = [
        MAGIC,
        1,
        RSRC1,
        cs.rsrc2,
        cs.threads[0],
        cs.threads[1],
        cs.threads[2],
        u32::from(program.wave64),
        u32::from(program.vgprs.max(1)),
        (code.len() / 4) as u32,
    ];
    let mut out = Vec::with_capacity(40 + code.len());
    for w in header {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out.extend_from_slice(&code);
    Some(out)
}

struct Shared {
    root: ID3D12RootSignature,
    ring: usize,
    at: AtomicUsize,
}
// SAFETY: D3D12 objects are free-threaded; the ring is ours.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

fn shared() -> Option<&'static Shared> {
    static SHARED: OnceLock<Option<Shared>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            let host = crate::host::host()?;
            let source = "[RootSignature(\"RootConstants(num32BitConstants=16, b0)\")]\n\
                          [numthreads(1, 1, 1)] void main() {}\n";
            let made = (|| -> Result<Shared, String> {
                let code = crate::host::compile(source, windows::core::s!("main"), windows::core::s!("cs_5_1"))
                    .map_err(|e| e.to_string())?;
                // SAFETY: the root signature is inside the shader.
                let root: ID3D12RootSignature =
                    unsafe { host.device.CreateRootSignature(0, &code) }.map_err(|e| e.to_string())?;
                let ring = crate::um::own(RING_BYTES, false).ok_or("no title memory below 4 GiB for the shadow tables")?;
                // The code reads tables at their 32-bit address: the card
                // must see the ring where the title does.
                if card(ring as u64, 4) != Some(ring as u64) {
                    return Err(format!(
                        "the card does not see title memory at its own address ({:#x} at {:?}); RADV_UM_IDENTITY=1 is needed",
                        ring,
                        card(ring as u64, 4)
                    ));
                }
                Ok(Shared {
                    root,
                    ring,
                    at: AtomicUsize::new(0),
                })
            })();
            made.inspect(|s| tracing::info!(ring = format_args!("{:#x}", s.ring), "native compute ready"))
                .inspect_err(|e| tracing::warn!(error = %e, "native compute off"))
                .ok()
        })
        .as_ref()
}

impl Native {
    fn pso(&self) -> Option<&ID3D12PipelineState> {
        self.pso
            .get_or_init(|| {
                let shared = shared()?;
                let host = crate::host::host()?;
                let blob = blob(&self.program)?;
                let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    // SAFETY: borrowed for the call.
                    pRootSignature: unsafe { std::mem::transmute_copy(&shared.root) },
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: blob.as_ptr().cast(),
                        BytecodeLength: blob.len(),
                    },
                    ..Default::default()
                };
                // SAFETY: a plain creation.
                unsafe { host.device.CreateComputePipelineState::<ID3D12PipelineState>(&desc) }
                    .inspect_err(|e| {
                        static SAID: AtomicU64 = AtomicU64::new(0);
                        if SAID.fetch_add(1, Ordering::Relaxed) < 8 {
                            tracing::warn!(error = %e, bytes = blob.len(), "a native compute pipeline was refused");
                        }
                    })
                    .ok()
            })
            .as_ref()
    }
}

/// GFX10 format and channel count of a PC (DXGI) format for typed buffer
/// loads and stores; formats outside the list stay translated.
fn gfx10_format(dxgi: u32) -> Option<(u32, u32)> {
    Some(match dxgi {
        2 => (77, 4),  // R32G32B32A32_FLOAT
        3 => (75, 4),  // R32G32B32A32_UINT
        6 => (74, 3),  // R32G32B32_FLOAT
        7 => (72, 3),  // R32G32B32_UINT
        10 => (71, 4), // R16G16B16A16_FLOAT
        11 => (65, 4), // R16G16B16A16_UNORM
        12 => (69, 4), // R16G16B16A16_UINT
        16 => (64, 2), // R32G32_FLOAT
        17 => (62, 2), // R32G32_UINT
        24 => (50, 4), // R10G10B10A2_UNORM
        26 => (36, 3), // R11G11B10_FLOAT
        28 => (56, 4), // R8G8B8A8_UNORM
        30 => (60, 4), // R8G8B8A8_UINT
        34 => (29, 2), // R16G16_FLOAT
        35 => (23, 2), // R16G16_UNORM
        36 => (27, 2), // R16G16_UINT
        41 => (22, 1), // R32_FLOAT
        42 => (20, 1), // R32_UINT
        43 => (21, 1), // R32_SINT
        54 => (13, 1), // R16_FLOAT
        56 => (7, 1),  // R16_UNORM
        57 => (11, 1), // R16_UINT
        61 => (1, 1),  // R8_UNORM
        62 => (5, 1),  // R8_UINT
        _ => return None,
    })
}

/// A GFX10.3 buffer descriptor (V#) as Mesa's `ac_build_buffer_descriptor`
/// makes one: raw views by bytes (OOB raw), structured and typed views by
/// elements of their stride (OOB structured), typed views with their
/// format and missing channels 0 (alpha 1).
pub(crate) fn buffer_descriptor(s: &BufferShape) -> Option<[u32; 4]> {
    const SEL_0: u32 = 0;
    const SEL_1: u32 = 1;
    const SEL_X: u32 = 4;
    const FORMAT_32_FLOAT: u32 = 22;
    const OOB_STRUCTURED: u32 = 1;
    const OOB_RAW: u32 = 3;
    let (stride, records, format, channels, oob) = if s.raw {
        let bytes = u64::from(s.elements) * u64::from(s.stride);
        (0, u32::try_from(bytes).ok()?, FORMAT_32_FLOAT, 4, OOB_RAW)
    } else if s.structured {
        (s.stride, s.elements, FORMAT_32_FLOAT, 4, OOB_STRUCTURED)
    } else {
        let (format, channels) = gfx10_format(s.format)?;
        (s.stride, s.elements, format, channels, OOB_STRUCTURED)
    };
    if stride >= 1 << 14 || s.address >> 48 != 0 {
        return None;
    }
    let sel = |c: u32| {
        if c < channels {
            SEL_X + c
        } else if c == 3 {
            SEL_1
        } else {
            SEL_0
        }
    };
    let word3 =
        sel(0) | sel(1) << 3 | sel(2) << 6 | sel(3) << 9 | format << 12 | 1 << 24 | oob << 28;
    Some([
        s.address as u32,
        (s.address >> 32) as u32 | stride << 16,
        records,
        word3,
    ])
}

/// Bytes the shadow tables took, and dispatches run natively or left.
static NATIVE: AtomicU64 = AtomicU64::new(0);
static LEFT: Mutex<Option<HashMap<&'static str, u64>>> = Mutex::new(None);

fn left(why: &'static str) -> bool {
    let mut left = LEFT.lock().unwrap();
    let left = left.get_or_insert_with(HashMap::new);
    let n = left.entry(why).or_default();
    *n += 1;
    if n.is_power_of_two() && *n >= 64 {
        tracing::info!(
            why,
            dispatches = *n,
            "native compute: dispatches left to the translation"
        );
    }
    false
}

/// The host heaps as the dispatch asks them (`draw.rs` looks up).
pub(crate) struct Hardware<'a> {
    /// Whether a table lies in a sampler heap.
    pub(crate) samplers: &'a dyn Fn(u64) -> bool,
    /// The card's bytes of the image or sampler named at an address: an
    /// image's 8 dwords, a sampler's 4 (then zeros); `None`: not an image or
    /// sampler the host heaps hold.
    pub(crate) words: &'a dyn Fn(u64) -> Option<[u32; 8]>,
}

/// What a root argument holds, as the dispatch sees it.
pub(crate) enum Arg<'a> {
    None,
    Table(u64),
    Constants(&'a [u32]),
    View(u64),
}

/// Runs `native` for a dispatch of `x`·`y`·`z` groups with the root
/// arguments `args` (by root slot). False: nothing recorded, the caller
/// translates.
pub(crate) fn dispatch<'a>(
    list: &HostList,
    native: &Native,
    args: &dyn Fn(u8) -> Arg<'a>,
    hardware: &Hardware,
    groups: [u32; 3],
    label: &dyn Fn() -> &'static str,
) -> bool {
    #[cfg(not(feature = "diagnostics"))]
    let _ = label;
    let Some(shared) = shared() else {
        return false;
    };
    let program = &native.program;
    let StageIo::Cs(cs) = &program.io else {
        return false;
    };
    let mut sgprs = [0u32; 16];
    // Shadow tables, by root slot: their bytes, then where they went.
    let mut tables: Vec<(u8, u64, Vec<u8>)> = Vec::new();
    for p in &program.layout {
        let at = usize::from(p.user_data);
        match (p.root, args(p.slot)) {
            (RootType::Constants, Arg::Constants(values)) => {
                for k in 0..p.sgprs as usize {
                    sgprs[at + k] = values.get(k).copied().unwrap_or(0);
                }
            }
            (RootType::Constants, Arg::None) => {}
            (RootType::Descriptor, Arg::View(address)) => {
                if card(address, 1) != Some(address) {
                    return left("a root view the card does not see at its address");
                }
                sgprs[at] = address as u32;
                if p.sgprs > 1 {
                    sgprs[at + 1] = (address >> 32) as u32;
                }
            }
            (RootType::Table, Arg::Table(table)) => {
                if !tables.iter().any(|t| t.0 == p.slot) {
                    tables.push((p.slot, table, Vec::new()));
                }
            }
            (RootType::ImmediateSampler, _) => {}
            _ => return left("a root argument the title did not set"),
        }
    }
    // Each table: every 32-byte slot up to the last one the code reads,
    // buffer views as descriptors, images and samplers as the host heaps
    // hold them, others zero (a zero descriptor reads 0).
    for (slot, table, bytes) in &mut tables {
        let entries = || {
            program
                .used
                .iter()
                .filter(|u| u.root == RootType::Table && u.slot == *slot)
        };
        let end = entries()
            .map(|u| u64::from(u.table_offset_dwords) * 4 + u64::from(u.dwords) * 4)
            .max()
            .unwrap_or(0)
            .next_multiple_of(SLOT);
        // A sampler table: each sampler the code reads where it reads it.
        if (hardware.samplers)(*table) {
            bytes.resize(end as usize, 0);
            for u in entries() {
                let at = u64::from(u.table_offset_dwords) * 4;
                let Some(words) = (hardware.words)(*table + at) else {
                    return left("a sampler the host heap does not hold");
                };
                for (i, w) in words.iter().take(u.dwords as usize).enumerate() {
                    let o = at as usize + 4 * i;
                    bytes[o..o + 4].copy_from_slice(&w.to_le_bytes());
                }
            }
            continue;
        }
        // Images the code reads, by their slot's offset.
        let images: Vec<u64> = entries()
            .filter(|u| u.dwords == 8)
            .map(|u| u64::from(u.table_offset_dwords) * 4)
            .collect();
        for &at in &images {
            if at % SLOT != 0 {
                return left("an image off a slot's start");
            }
        }
        bytes.resize(end as usize, 0);
        let read: Vec<u64> = entries()
            .map(|u| u64::from(u.table_offset_dwords) * 4 / SLOT * SLOT)
            .collect();
        for at in (0..end).step_by(SLOT as usize) {
            if images.contains(&at) {
                let Some(words) = (hardware.words)(*table + at) else {
                    return left("an image the host heap does not hold");
                };
                for (i, w) in words.iter().enumerate() {
                    let o = at as usize + 4 * i;
                    bytes[o..o + 4].copy_from_slice(&w.to_le_bytes());
                }
                continue;
            }
            let Some(view) = crate::descriptor::view(*table + at) else {
                continue;
            };
            let Some(shape) = buffer_shape(&view) else {
                // A slot the code names must be a buffer; others (an image
                // between them) stay zero.
                if read.contains(&at) {
                    return left("a table slot the code reads that is no buffer view");
                }
                continue;
            };
            let bytes_used = if shape.raw {
                u64::from(shape.elements) * u64::from(shape.stride)
            } else {
                u64::from(shape.elements) * u64::from(shape.stride.max(1))
            };
            if bytes_used > 0 && card(shape.address, bytes_used) != Some(shape.address) {
                return left("a buffer the card does not see at its address");
            }
            let Some(words) = buffer_descriptor(&shape) else {
                return left("a buffer view without a descriptor (format)");
            };
            for (i, w) in words.iter().enumerate() {
                let o = at as usize + 4 * i;
                bytes[o..o + 4].copy_from_slice(&w.to_le_bytes());
            }
        }
    }
    let Some(pso) = native.pso() else {
        return left("no native pipeline");
    };
    // Into the ring, each table 256-byte aligned.
    for (slot, _, bytes) in &tables {
        let len = bytes.len().max(16).next_multiple_of(256);
        let mut start = shared.at.fetch_add(len, Ordering::Relaxed) % RING_BYTES;
        if start + len > RING_BYTES {
            start = 0;
            shared.at.store(len, Ordering::Relaxed);
        }
        let address = shared.ring + start;
        // SAFETY: inside the ring, which is ours; the card reads it after
        // the list is submitted.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), address as *mut u8, bytes.len()) };
        for p in program
            .layout
            .iter()
            .filter(|p| p.root == RootType::Table && p.slot == *slot)
        {
            sgprs[usize::from(p.user_data)] = address as u32;
        }
    }
    let user_sgprs = (cs.rsrc2 >> 1 & 0x1F) as usize;
    // SAFETY: an open list; root signature, pipeline and constants match.
    unsafe {
        list.list.SetComputeRootSignature(&shared.root);
        list.list.SetPipelineState(pso);
        list.list.SetComputeRoot32BitConstants(
            0,
            user_sgprs.max(1) as u32,
            sgprs.as_ptr().cast(),
            0,
        );
        // Diagnostics: the card's time of a sampled dispatch, by program
        // (`VICTORY_PASS_SAMPLE=1`, `VICTORY_PASS_SAMPLE_SHADERS=1`).
        #[cfg(feature = "diagnostics")]
        let _sample = crate::host::rtstamps::sample_named(|| &list.list, label);
        list.list.Dispatch(groups[0], groups[1], groups[2]);
    }
    let n = NATIVE.fetch_add(1, Ordering::Relaxed) + 1;
    if n.is_power_of_two() && n >= 16 {
        tracing::info!(
            dispatches = n,
            "native compute: dispatches run as the title's own code"
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_descriptor_matches_mesa() {
        let s = BufferShape {
            address: 0x1_2345_6780,
            elements: 64,
            stride: 4,
            raw: true,
            structured: false,
            format: 0,
        };
        // ac_build_raw_buffer_descriptor on GFX10.3: X Y Z W, 32_FLOAT,
        // RESOURCE_LEVEL 1, OOB raw.
        assert_eq!(
            buffer_descriptor(&s),
            Some([0x2345_6780, 0x0000_0001, 256, 0x3101_6FAC])
        );
    }

    #[test]
    fn typed_descriptor_fills_missing_channels() {
        let s = BufferShape {
            address: 0x1000,
            elements: 10,
            stride: 8,
            raw: false,
            structured: false,
            format: 16,
        };
        let d = buffer_descriptor(&s).unwrap();
        assert_eq!(d[1], 8 << 16);
        assert_eq!(d[2], 10);
        // X Y 0 1, 32_32_FLOAT, OOB structured.
        assert_eq!(
            d[3],
            4 | 5 << 3 | 0 << 6 | 1 << 9 | 64 << 12 | 1 << 24 | 1 << 28
        );
        assert_eq!(buffer_descriptor(&BufferShape { format: 999, ..s }), None);
    }
}
