# Settings reference

[Back to README](../README.md)

"Unset" means no value is defined by default. The "Values" column lists menu
choices or the accepted range.

### Display and performance

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_PANEL` | `full` | full, compact, fps, off | Performance panel: everything, graph and summary line, frame rate only, or off. `F3` hides it; `Shift+F3` steps through modes |
| `VICTORY_LOG` | `info` | info, warn, error, off | Log level (stderr and run log). Also accepts a filter such as `victory_gpu=warn,info` |
| `VICTORY_PRESET` | unset | potato, low, medium, high, ultra | Preset base (see [Presets](../README.md#presets)) |
| `CONSOLE` | `series-x` | series-x, series-s | Console profile |
| `VICTORY_OUTPUT` | `2560x1440` | 1280x720, 1664x936, 1920x1080, 2560x1440, 3840x2160 | Output size. With FSR 4, 3840x2160 unless set. Series S: 1920x1080 unless set; larger sizes stop the title while it starts ([#66](https://github.com/lobomfz/VIctory-xmem/issues/66)) |
| `VICTORY_FULLSCREEN` | unset | 0, 1 | `1`: borderless fullscreen |
| `VICTORY_FULLSCREEN_RES` | unset | Same sizes as `VICTORY_OUTPUT` | Fullscreen size, if not the screen's |
| `VICTORY_PILLARBOX` | unset | 0, 1 | With `VICTORY_FULLSCREEN=1`, black bars on non-16:9 screens. Uses a little more VRAM |
| `VICTORY_FRAME_INTERVAL_MS` | unset | 0, 16.667, 20, 33.333, 50, 100 | Frame interval in ms: 16.667 is 60 fps, 33.333 is 30 fps, 0 is no wait. Unset follows the title |

### Upscaling and frame generation

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_FSR_4K` | unset | quality, balanced, performance | FSR 4 (or FSR 3.1 fallback on RDNA 2/3) to the output size. **Requires `CONSOLE=series-x` and `./setup.sh fsr4`** |
| `VICTORY_FSR_PROVIDER` | unset | 3.1 | Use the analytic FSR 3.1 upscaler even where the FSR 4.1 network is offered. On an RX 6700 XT (RDNA 2, no matrix units) it measured about +7% fps (25.2 vs 23.5 at 5120x1440 from a 1706x480 render), with a softer image |
| `VICTORY_FSR_HOST` | unset | 0, 1 | FSR 4 for the title's own upscaling at its own sizes, any profile (`CONSOLE=series-s`: 720p to 1080p). **Requires `./setup.sh fsr4`** |
| `VICTORY_FSR_AUTO_EXPOSURE` | unset | 0 | `0`: the host upscaler without its own exposure, which the title asks for. With FSR 4's INT8 build (RDNA 3) the shade otherwise comes out at about half its brightness. Only the title's own temporal upscaling (`VICTORY_FSR_4K`, `VICTORY_FSR_HOST`), not frame generation. Other values are ignored with a warning |
| `VICTORY_FSR_PRE_EXPOSURE` | unset | a number above 0 | The pre-exposure each upscaling tells the host in place of the title's 1; the picture keeps its level. With FSR 4 INT8, `0.25` and `VICTORY_FSR_AUTO_EXPOSURE=0` give the shade as without FSR (measured without frame generation; with it, some runs still come out dark). Only the title's own temporal upscaling. `0`, negative or non-numbers are ignored with a warning and the title's value is kept |
| `VICTORY_FIDELITYFX_FRAMEGEN` | unset | 0, 1, 4 | AMD frame generation (FSR 3.1) over FSR 4. An interface presented on its own plane stays sharp; otherwise it is interpolated with the scene. `4`: experimental ML frame generation (FSR FG 4.x from the driver), always direct, never the proxy; when the driver's generator is missing or refuses, it falls back to the built-in FSR 3.1 generator on the direct path (as `1` with `VICTORY_FIDELITYFX_FRAMEGEN_DIRECT=1`, HUD `FG:DIRECT`); with ML, frames without a matching camera are shown real only (HUD `FG:ML-NOCAM`). **Requires RDNA 4, a Windows 11 prefix (run `./setup.sh win11` once) and an amdxc64.dll shim with MLFG support from GE-Proton 11, Proton-EM 10.0-33+ or proton-cachyos (`./setup.sh fsr4` picks it)** |
| `VICTORY_FIDELITYFX_FRAMEGEN_DIRECT` | unset | 0, 1 | With `VICTORY_FIDELITYFX_FRAMEGEN=1`: no AMD proxy swap chain; frames are generated and presented on VIctory's own queue. The real frame is shown about half a frame after the generated one |
| `VICTORY_FIDELITYFX_FRAMEGEN_FIX_EDGE` | on | 0 | With FSR 3.1 frame generation (`VICTORY_FIDELITYFX_FRAMEGEN=1`, or `4` after its fallback; never the ML generator): generated frames fade to the real frame at the screen edges while the camera moves, so no smeared band appears there. Needs `./setup.sh fsr4`. `0` keeps AMD's pass |
| `VICTORY_FIDELITYFX_FRAMEGEN_FIX_VEHICLE` | on | 0 | With FSR 3.1 frame generation: generated frames show the real frame on the player's vehicle and on the road around it, so its tail doesn't smear across the road. The vehicle is found each frame from the title's stencil, depth and motion; traffic, pedestrians and signs are left alone. Needs `./setup.sh fsr4`. `0` turns it off |
| `VICTORY_UI_PLANE` | unset | 3840x2160 | Separate 4K HUD plane, including with host FSR |
| `VICTORY_PRESENT_TIMING` | unset | 0, 1 | Logs Present time, successful render presents, generated frames and display timestamps where available |
| `VICTORY_LATE_FENCE` | unset | 0, 1 | Submits behind in-flight cross-queue fences instead of draining on the CPU. Helps some 1% lows (empirical) |
| `VICTORY_BAKE_SOURCES_ONLY` | unset | 0, 1 | Prepare a decoration bake's named textures and skip the broad pre-bake queue pass only for a complete recognized binding layout with successful preparation. Experimental. Missing inputs or failed preparation retain the broad pass |

### Offline user

Set `VICTORY_GAMERTAG` in `run.conf` to change the local display name returned by the user API. The value accepts 1–15 printable ASCII bytes (quote it if it contains spaces); unset, empty or invalid values use `Player`. This does not change the local user ID or an Xbox account. Restart the game after changing it.

### Input and audio

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_KBM_PC` | unset | 0, 1 | PC-style keyboard and mouse (see [Controls](CONTROLS.md)) |
| `VICTORY_DUALSENSE` | unset | 0, 1 | DualSense on USB: light bar, adaptive triggers and haptics |
| `VICTORY_DUALSHOCK` | unset | 0, 1 | DualShock 4 on USB or Bluetooth: light bar colours only |
| `VICTORY_RUMBLE_GAIN` | `2` | 0.5 to 8 | Controller motor strength |
| `VICTORY_DUALSENSE_RUMBLE` | unset | 0, 1 | `0`: leaves the motors of either Sony controller alone. The name is historical; it applies to both |
| `VICTORY_HAPTICS_GAIN_DB` | `8` | 0, 4, 8, 12, 14 | DualSense haptics gain in dB |
| `MUTE` | unset | 0, 1 | `1`: no sound |

The audio coprocessor's convolutions (reverbs) are not computed. A convolution whose impulse response has at least 98% of its energy in its first ~64 ms (a speaker filter, such as the phone) passes its input through; room reverbs give silence, so rooms sound dry. The log line "audio DSP stream shape first activated" appears once for each response shape, with `passes` and `early_share` (that energy share).

### Ray tracing, memory and paging

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_BVH_BUILDER` | `1` | 0, 1 | Ray tracing; `0` turns it off |
| `VICTORY_BVH_HARDWARE` | unset | 0, 1 | Ray tracing with the card's own node test; `0` runs without it |
| `VICTORY_BVH_LOOKAHEAD` | `0` | 0, 1 | After serving shader faults, try to show up to four adjacent 4 MiB cells in existing in-place mirrors. Compare page faults, frame times and rendering against `0` |
| `VICTORY_UNIFORM_GUEST_LOADS` | `0` | 0, 1 | Opt in to uniform descriptor selection for scalar guest loads with a proven dispatch-uniform address |
| `VICTORY_AMBIENT_ALPHA` | `1` | 0, 0.5, 1, 2, 4 | Holds the light volume of indoor dust and particles to this multiple of the surrounding light. `0`: the title's own |
| `VICTORY_PAGES` | unset | 0, 1 | `0`: no title-memory paging; memory stays where it starts (RAM or card) |
| `VICTORY_PAGE_PASS_MS` | `400` | 200, 400, 800 | Paging interval in ms |
| `VICTORY_PAGE_MOVE_MB` | `32` | 16, 32, 64, 128 | Paging pass budget in MiB |
| `VICTORY_PAGE_RESERVE_MB` | `768` | 384 to 2048 | Free VRAM kept unallocated by paged title memory promotions (in MiB; lower values such as `512` help 8 GB cards keep pages resident during long sessions while preserving the 384 MiB low-memory watermark) |
| `VICTORY_PAGE_ADAPTIVE` | unset | 0, 1 | Adjusts the paging budget using migration time and present intervals |
| `VICTORY_RESIDENCY_STICKY` | unset | 0, 1 | Stops pages going to the card only to come back when the CPU touches them: a pool (not write-combined) whose recent promotions mostly came back sends only its 16 hottest pages a pass until that falls under a quarter, a page a touch brought down waits 10 s before it goes up again, and at most 64 pages go down for a touch a pass. Paging (AMD with this repo's Mesa) only |
| `VICTORY_KICK_SPLIT` | unset | 0, 32, 64, 128 (pages) | Sends a paging pass's moves to the driver in chunks of at most so many 64 KiB pages instead of all at once, so no single move holds the card's page tables for long. Paging only |
| `VICTORY_CLUSTER_GUEST_LOADS` | `0` | 0, 1 | Opt in to grouping up to eight consecutive global loads with a shared, available guard and a proven common directory page |
| `VICTORY_REUSE_GUEST_PAGES` | `0` | 0, 1 | Opt in to reusing immutable guest page-directory lookups across provably in-page offsets. Fault reporting and payload accesses keep their original ordering. |
| `VICTORY_POOL_MOVE` | unset | 0, 1 | Drains occupied texture blocks under VRAM pressure |
| `VICTORY_GEOMETRY_ON_CARD` | unset | 1, views | Copies each buffer the title places from its streaming heap (vertex, index, meshlet and instance data, final once placed) once into card memory and points the card at the copy; the title's CPU keeps its own bytes. `views`: the root views the title sets from a buffer's CPU address keep reading it over the bus. Refuses, and says so, on any build but Series X 1.0.2.1. Counts in the `stats: geometry on card` line. Off by default |
| `VICTORY_GEOMETRY_ON_CARD_MB` | `1024` | 128 and up | Card memory for those copies at most, in MiB (taken 128 at a time, within the card's room for title memory) |
| `VICTORY_HEAP_SPAN_INDEX` | `0` | 0, 1 | Maintain buffer-copy bounds as descriptor slots change. Compare against the default full fold on the same streaming route |
| `VICTORY_CARD_PULL` | unset | 0, 1 | How title memory on the card is read (details below) |
| `VICTORY_CARD_PULL_BATCH` | `1` | 0, 1 | Groups GPU readback of title memory up to 16 MiB when one mirror covers the whole group. `0` uses the original 4 MiB copy size |
| `VICTORY_PAGES_SEEN` | unset | 0, 1 | Also moves pages that were shown but never read hot to the GPU. Off by default because they filled VRAM at 8 MB/s (empirical) |
| `VICTORY_PAGES_STREAM_FRESH` | `5000` | 0, 5000, 15000 | With `VICTORY_PAGES_SEEN=1`: ms a page stays off those moves after the title streams into it (a streamed page on the card goes down). Streamed textures are read by the CPU in that time and then stay in system memory; streamed buffers only the GPU reads move up after. 0 turns it off |
| `VICTORY_GPU_GUARD` | unset | 0, 1 | Stop a play run before the card driver's GTT limit on 16 GB APUs, instead of letting the kernel freeze the desktop when it is reached. Off by default; `VICTORY_STEAMDECK=1` is its Steam Deck name |
| `VICTORY_GPU_GUARD_PERCENT` | `85` | 80, 85, 90 | GTT percentage at which `VICTORY_GPU_GUARD` stops the run |
| `VICTORY_RAM_GUARD_STALL` | `40` | 0, 20, 30, 40, 50 | With the guard on: RAM-pressure `full` percentage over 10 s that stops the run; 0 turns this off |
| `KEEP_FREE` | `8192` | 2048, 4096, 8192, 12288 | MiB of RAM left to the system. 2048 by default on hosts with 18 GiB or less |
| `VICTORY_TILE_HEAP_MB` | unset | 3977, 4500, 5000, 5500 | Series X streaming heap in MiB (the title's own is 6236). 3977 is Series S's size: much less pinned RAM, for PCs with 16 GB. Series X may stream more and count on the larger heap, so it can show late or blurry textures or other issues. See [16 GB of RAM](../README.md#16-gb-of-ram) |

`VICTORY_CARD_PULL`:

- `0`: the CPU reads GPU memory.
- `1`: the GPU copies it.
- Unset: copies are used only where the CPU reads under 1000 MB/s. The runtime
  also disables copies after 64 MiB if they run below 1.25x CPU speed.
- The log line `unified memory: the CPU reads` reports the CPU speed.

### Detail and scene

These are all optional. Where the default is unset, the title's own setting is
kept.

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_LOD_SCALE` | `1.0` | 0.05 to 1.0 | Model detail distance. Lower: fewer draws, more pop-in. Empirical examples: 1.0 is 1,000 m, 0.1 is 145 m |
| `VICTORY_SMALL_CULL` | `1.0` | 0.25 to 128 (menu: 1.0 to 16.0) | Small-object cull threshold. Higher removes small objects sooner |
| `VICTORY_VEHICLE_LOD_BIAS` | `0.0` | -2 to 4 (menu: -1.0 to 4.0) | Higher simplifies distant vehicles sooner |
| `VICTORY_LOW_SHADOWS` | unset | 512, 768, 1024, 1280, 1536, 2048 | Shadow map resolution |
| `VICTORY_SHADOW_CASCADES` | unset | 1, 2, 3 | Active shadow cascades |
| `VICTORY_SHADOW_DIST` | unset | low | Shorter extended and four-cascade shadow distances |
| `VICTORY_GRASS_SHADOWS` | unset | 0 | Grass shadows off |
| `VICTORY_SHADOW_EXTRAS` | unset | 0 | Alpha-tinted and particle shadows off |
| `VICTORY_LOW_VOLUMETRIC` | unset | 1 | Forces the 128px, 7-mip volumetric/reflection map |
| `VICTORY_VOLUMETRIC_QUALITY` | unset | 0 to 3 | Volumetric raymarch and lighting quality |
| `VICTORY_TREE_QUALITY` | unset | 0 to 3 | Tree LOD quality |
| `VICTORY_TREE_TESS` | unset | 0 | Tree tessellation off |
| `VICTORY_FOLIAGE_TIER` | unset | 0 | Low foliage distance tier |
| `VICTORY_TESS_LOW` | unset | 1 | Low tessellation and deep-surface quality |
| `VICTORY_ITER_TIER` | unset | 0 | Low subsystem iteration count tier |
| `VICTORY_WORLD_DIST_SCALE` | unset | 0.05 to 1.0 | Scales the squared world LOD0/LOD1/LOD2 distances |

### Startup and cache

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_SKIP_BINK` | unset | 1, all | `1`: skips one-time movies. `all`: also skips looping menu backgrounds, which stay dark |
| `VICTORY_SKIP_INTRO` | unset | 0, 1 | Skips only the intro movie |
| `VICTORY_WARM` | unset | 0, 1 | `0`: no pipeline preparation before start |
| `VICTORY_WARM_JOBS` | unset | 1 to 64 | Pipeline preparation processes. Unset: half the logical processors, at least 1 and at most 16, limited by memory |
| `VICTORY_WARM_SYNC` | unset | 0, 1 | `1`: syncs each prepared pipeline file to disk (slower) |

A preparation worker can use two CPU threads. Too many processes can stall
preparation on some systems; if workers stop making progress, lower
`VICTORY_WARM_JOBS` (for example, to 10). An explicit value overrides the CPU
and memory limits of the default. For standalone `victory warm`, `--jobs`
takes precedence over `VICTORY_WARM_JOBS`.

### Textures and glass

| Setting | Default | Values | Effect |
|---|---|---|---|
| `VICTORY_PLACED_COPIED` | unset | 0, 1 | Shares GPU-written mips with compatible placed views, including views made after a copy |
| `VICTORY_KEEP_GPU_WRITTEN` | unset | 0, 1 | Deferred uploads preserve mips written by earlier GPU submissions by default. `1` also refreshes CPU-backed mips in new uploads after a GPU copy. `VICTORY_PLACED_COPIED=1` selects that behavior when unset. `0` disables the protection for comparison. |
| `VICTORY_GLASS_DITHER_OFF` | unset | 0, 1 | Stops blinking stripes on house window glass |
| `VICTORY_GLASS_DIRT_OPACITY` | unset | 0.2 to 0.6 | Removes grey vertical drips on house window glass; 0.4 keeps average brightness |
| `VICTORY_QUAD_GUARD` | unset | 1, 2 | Gives 0 for a pixel quad read from a neighbour that did not run the block, against noise; 2 also covers pixel swizzle quad reads |
| `VICTORY_KILL_CONTINUE` | unset | 0, 1 | Keeps killed pixels in their quad, for blinking frosted-glass lines |
| `VICTORY_INDIRECT_SPLIT_AFTER_WRITE` | `1` | 0, 1 | An indirect draw recorded after a compute shader that writes buffers gets its own clamp pass, after that write, instead of one clamped before the title's culling rewrote its arguments (vehicle bodies missing or black, [#523](https://github.com/lobomfz/VIctory-xmem/issues/523)). Dispatches are not split. `0`: as before |

### Experimental speed switches

Listed in the menu under Performance.

| Setting | Effect |
|---|---|
| `VICTORY_RECORD_PLACES=1` | Shaders find a texture's view at the places its record in the title's heap carries instead of hashing its key every wave (`2`: typed buffers too). Off by default; changes the translations, so shaders are prepared again once (`./run.sh shaders` and a warm) |
| `VICTORY_RECORD_RANGES=1` | Shaders read a buffer they read as raw bytes (constant buffers among them) by its record in the title's heap alone: a constant buffer by the address and size its record names, any other buffer by the range the host writes into its record, instead of looking it up in the host's table (one load less in the chain before the data, some 15 scalar instructions less per buffer). Typed buffers then hash their places at any `VICTORY_RECORD_PLACES` level. Off by default; changes the translations, so shaders are prepared again once |
| `VICTORY_PARTS_ONE_CALL=1` | A submission's joined parts go to the queue in one `ExecuteCommandLists` call, with a global barrier between each two parts, instead of one call each (fewer kernel submissions a frame). Needs enhanced barriers. Off by default; the per-second "calls to the queue per frame by submissions sent ahead" line counts them |
| `VICTORY_KEEP_HOST_BUFFERS=1` | Host lists' and preludes' command allocators are kept instead of made anew every 60 s, and idle host lists are not let go for age, while the card's memory is within its budget: the driver's command memory (command and upload blocks, in the card's memory) stays at the largest a list recorded instead of being freed and grown back block by block, each free an unmap whose page-table update waits for all queued work. Off by default; the per-second "host command allocators a second" line counts what is made and let go |
| `VICTORY_SWEEP_SETTLE=1` | With submissions sent ahead, the once-a-second sweep (idle shadow windows, staging buffers, host copies, pool blocks) waits for the card to drain every 1.5 s, as before. Off by default: the sweep runs behind flights, as all it frees is retired or held by no list |
| `VICTORY_LONG_FRAMES=<n>` | How many frames of 50 ms or more get a "long frame" line (50,000 by default; was 5,000) |

### Runtime-only settings

These are not in `run.conf.default`, apart from `VICTORY_MENU=0`, which is
mentioned in its header. Diagnostics settings are listed under
[Diagnostics](DIAGNOSTICS.md).

| Setting | Effect |
|---|---|
| `VICTORY_MENU=0` | Disables the settings menu |
| `VICTORY_INDIRECT_SINGLE_RECORD=1` | Experimental single-record GPU indirect clamp; falls back to the existing clamp for other records or if the specialized pipeline is unavailable. Off by default |
| `VICTORY_MOUSE_SENS` | Scales mouse look |
| `VICTORY_MOUSE_INVERT_Y=1` | Inverts mouse Y |
| `VICTORY_HAPTICS_LOG=1` | Logs haptic levels |
| `VICTORY_BENCH_MINUTES` | Benchmark length: 1 to 240, default 5 |
| `VICTORY_METER_OCCLUDED=1` | The frame meter also counts frames the swap chain did not show because the window is covered, for timing runs behind other windows. Off by default |
| `VICTORY_BENCH_ROUTE` | `downtown`, or the experimental `drive`: a route for benchmark runs; see [Benchmark routes](../README.md#benchmark-routes). Off without it |
| `VICTORY_AMBIENT_NIGHT` | `1[,<floor>]` (`floor` clamped `0..=0.025`, default `0.02`): enables a night-gated indirect ambient lift in the ambient stand-in, leaving daytime scenes untouched. Off by default |
| `VICTORY_AMBIENT_NIGHT_GATE` | `<hi>,<width>` (default `0.04,0.028`): slow-mean luma threshold and transition width for `VICTORY_AMBIENT_NIGHT` (gate is 1 at or below `hi - width`, 0 at or above `hi`) |
| `VICTORY_SHADOW_LIFT` | `0.0..=1.0` (default `0`): night-gated exponential shadow toe applied in the display composer to the 3D scene plane before UI composition (`gain = 1 + lift * night_gate * exp(-l / 0.14)`). Preserves pure black and highlights; requires `VICTORY_AMBIENT_NIGHT=1` for the gate |
| `VICTORY_SHARPEN` | `0.0..=1.0` (default `0`): dark-attenuated 5-tap Contrast Adaptive Sharpening (CAS) applied in the display composer to the 3D scene plane only, leaving the UI overlay untouched |
| `VICTORY_RAGE_SETTINGS` | `dump` and/or comma-separated `key=val` overrides for RAGE 9's native `0x6F8` graphics settings block at `frame_settings_mgr_apply` (build 1.0.2.1; fail-closed on prologue mismatch). Values are clamped to valid enum/range tables; `dump` alone is read-only. Off and unhooked when unset |
| `VICTORY_ROOT_BIND_CACHE=1` | Skips redundant typed host root-descriptor (`CBV`/`SRV`/`UAV`) and root descriptor-table binds when the command list already holds the same `(kind, handle/VA)` under the active root signature and heaps. Off by default |
| `LSFGVK_PROFILE=<profile>` | [lsfg-vk](https://lsfg-vk.dev) 2.x frame generation with that profile from its `conf.toml`. Off by default |
| `LSFG_PROCESS=<entry>` | The equivalent for lsfg-vk 1.0 |
| `VERBOSE=1` | Turns Wine, vkd3d-proton and DXVK log lines back on |
| `VICTORY_SKIP_MEM_FAULTS` | `1` leaves out the fault notes of pages without a copy (faster shaders, missing pages are not brought in). Off by default. |
| `VICTORY_SKIP_BUFFER_BOUNDS` | `1` leaves out the per-access buffer length clamp. Off by default. |
| `VICTORY_GUARD_IDLE_LDS_READS` | `1`: an inactive lane's shared-memory read takes an in-bounds address (xmem PR #780). Own shader cache identity. Off by default. |
| `VICTORY_RAY_EXTENT_MAX` | A positive float: every ray of the title's BVH node tests is clamped to that extent (xmem PR #711). Unset: no ceiling. |
| `VICTORY_LATE_MOST=<n>` | Soft cap on host command lists in flight before the submission thread waits for landings (64 to 512, default 256 as before; xmem PR #385). |
| `VICTORY_SKIP_PIPELINES=<hash>,<hash>` | Skips every draw, dispatch and indirect execution of a pipeline that uses one of these shaders (16-digit hashes as the pipeline diagnostics print them), to leave out a pass that hangs a GPU. Honoured in release builds too (xmem PR #783). Unset by default. |
| `VICTORY_ALLOCATOR_REMAKE_SPREAD_MS=<n>` | Spreads the age-based replacement of command allocators over up to `n` ms while the card is within its memory budget (fewer replacements at once: smoother submits; xmem PR #781). Unset or 0: as before. |
| `VICTORY_DEPTH_TWIN_SKIP` | `0` brings a depth twin up to date before a full clear or copy overwrites it anyway (before xmem #720/#723). On by default. |
| `VICTORY_RASTER_DEDUP` | `0` sends repeated viewports, scissors and topology again (before xmem #726). On by default. |
| `LEONUESEN_BENCH_DIAG` | `1` runs `--bench` with the diagnostics build (add `VICTORY_PASS_TIMING=1 VICTORY_AB=0` for the card time per kind of pass) |
| `VICTORY_BENCH_GROUND_WAIT` | Seconds a benchmark route waits at its start for the ground to stream in, 60 to 300 (upstream #757). The launcher's `--bench` sets 180 when unset; the game alone waits 60. Use the same value in both arms of an A/B |
| `VICTORY_BENCH_HOLD_LOW` | `0`: the drive and downtown routes hold the player 300 m over their start while its ground loads, as before test.29; by default lowered to 40 m after 15 s, as the walk does (held high, the ground never loaded) |
| `LEONUESEN_AUTO_SPIEL` | `1`: Auto on an RX 6000 with 8 GB picks Spiel (as test.28/29 did); by default it picks Ausgewogen (in the city Spiel fell to 18–20 fps native on the 6600 XT) |
| `VICTORY_MESH_RUN_DROP` | `1`: measuring only, pictures go wrong. Leaves out mesh executions that follow one of the same pipeline (upper bound for merging them). |
| `VICTORY_FLAT_MEMORY` | `1`: title memory through the flat 2 GiB windows of the buffer records, no page directory or fault notes per access (from clankerVI). Off by default. |
| `VICTORY_ASYNC_QUEUE` | `1` (experiment, with `LEONUESEN_ASYNC_COMPUTE=1`): the title's compute-queue submissions run on a host compute queue of their own and overlap the graphics work; a third queue keeps the landing order (one fence, numbered). Cross-queue waits met by work still on the card become waits on the card. Depth twins are left out on compute lists (counted). Stats line "async queue per frame". Off by default. |
| `VICTORY_PASS_SAMPLE_SHADERS` | `1` (diagnostics build, with `VICTORY_PASS_SAMPLE=1`): the sampled dispatches and draws are summed by their shaders (`game: compute direct compute:<hash>`), the 60 costliest per report. Off by default. |
| `VICTORY_NARROW_WAITS` | `1`: a barrier group of the title waits only for the stages (compute, draws) that ran since the list last waited for them; after writes through unordered access only draws whose shaders store count. A wait with nothing left is left out. Copies, clears, resolves and our own passes count as everything. Stats line "narrowed waits per frame". Off by default. |
