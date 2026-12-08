# Leonuesen xmem line (branch `xmem`)

This branch is **VIctory-xmem** by lobomfz and its contributors
(https://github.com/lobomfz/VIctory-xmem, imported unchanged at `37bb30f`, 30.11.2026),
packed with the Leonuesen launcher into one AppImage for **SteamOS**:

- `victory.exe` built from this tree (as xmem's `build.sh`: `-C target-cpu=x86-64-v3`)
- **RADV from Mesa 26.3.1 with xmem's `patches/mesa.patch`**: the title's memory mapped into
  the card as the console shares it, so it is not copied back and forth every frame. Carried in
  the AppImage and given to the Vulkan loader with `VK_DRIVER_FILES`; the system's Mesa is not
  touched (`packaging/mesa/build-radv.sh`)
- **vkd3d-proton `71cae091` with xmem's two patches** (`d3d12.dll`, `d3d12core.dll`), DXVK 3.1.1's
  `dxgi.dll` and Microsoft's DXC, beside `victory.exe`, overridden native
- Proton Experimental from Steam, with the view-tree wineserver the Leonuesen launcher already
  builds (`packaging/wineserver`)
- Prefix and caches of its own (`~/.local/share/leonuesen/prefix-xmem`, `cache-xmem`); saves,
  settings and the game folder are shared with the Dark line

Releases are **pre-releases** named `xmem-vX.Y.Z-test.N` (`.github/workflows/xmem-appimage.yml`), run
by hand on the branch `xmem`: `gh workflow run xmem-appimage.yml --ref xmem -f release_tag=<tag>`.
A push to `xmem-release/<tag>` still works, but caches belong to the branch they were made on: such a
run built RADV and vkd3d-proton anew, their binaries changed with every release, and the player's
shader and pipeline caches were made anew each time (06.12.2026). The normal Leonuesen AppImage never
offers them; the xmem AppImage updates only from them.

Settings of this line (from xmem's `run.sh`, changed for an RX 6600 XT): ray tracing off
(`VICTORY_BVH_BUILDER=1` turns it on), 1920x1080 output (`VICTORY_OUTPUT`), borderless fullscreen
with `LEONUESEN_FULLSCREEN=1`. **Resizable BAR** should be on: without it the title's memory stays
in RAM and the card reads it over the bus.

## Versions

- `xmem-v0.1.1-test.27` (07.12.2026): a new quality "Spiel" (`LEONUESEN_QUALITY=game`) for Series S and Series X: the picture as the game makes it, nothing cut (no preset, as Original: output at the screen's size, FSR Quality on Series X), the title's own settings all back as it had them (sight, grass, motion blur, film grain and other post effects included), and only three values that change nothing of its look: anisotropic filtering 16x (the title had 0), texture streaming at 10 levels a frame (blurry for seconds at 5 at our frame rates) and the title's compute on the graphics queue (the half-black boat; `LEONUESEN_ASYNC_COMPUTE=1` as the title has it). Auto picks it on RX 9000 with 16 GB (was Original); the 6600 XT's Auto stays Ausgewogen. RX 9000's profile also holds the pictures to 60 (`LEONUESEN_FPS_LIMIT=60`, MangoHud, frame generation counted): an even 30 native doubled by ML frame generation; the start window's Bildratenbegrenzung has Auto (the card's own), Aus, 20, 24, 30, 60, and an explicit Aus stays off. Lossless x2 stays the 9070's alternative.
- `xmem-v0.1.1-test.28` (07.12.2026): Auto on an RX 6000 with 8 GB (the 6600 XT) picks Spiel too (was Ausgewogen; `LEONUESEN_AUTO_SPIEL=0` the old pick): on Series S it cost 5 % standing and 7 % walking (23.2/24.5 and 26.9/28.9 fps native, ~46 with Lossless x2), with as many long frames as Ausgewogen after the first minute, 0 crashes in 20 minutes of runs. Benchmark routes wait up to `VICTORY_BENCH_GROUND_WAIT` seconds for the ground at their start (60 to 300, after upstream #757; `--bench` sets 180): the downtown and drive starts gave up after 60 s on a cold cache, so the runs stood at the spawn. `tools/run-frames.py` reads a run's log: 5 s windows below 25, frames of 50/100/250 ms per minute, a timeline by clock, errors; `--play` keeps and reads the newest play session.
- `xmem-v0.1.1-test.29` (07.12.2026): the drive and downtown benchmark routes lower the held player to 40 m after 15 s while their start's ground loads, as the walk does (`VICTORY_BENCH_HOLD_LOW=0`: held 300 m up as before). Held high, the ground never loaded, not in 180 s, and both routes stood at the spawn; the walk's start, the same place as the drive's, loads in 17 s lowered. Benchmark only; nothing of the game changes.
- `xmem-v0.1.1-test.30` (08.12.2026): Auto on an RX 6000 with 8 GB picks Ausgewogen again (`LEONUESEN_AUTO_SPIEL=1`: Spiel). The owner's own drive through the city with Spiel fell to 18–20 fps native, about 30 with Lossless x2 at times; Spiel stays in the start window to choose. From upstream (merged into lobomfz/VIctory-xmem `old-main` on 07.12., or open): #771 (RADV: a tail slack in every command-buffer upload, a widened push-constant load read up to 28 bytes past it; RADV is rebuilt), #750 (vkd3d-proton: vertex buffer slots up to 32 marked for update, old buffers kept on a rebound slot), #775 (host object retirement lag at startup), #597 (a draw after a compute write opens a new indirect batch: draws were lost), #782 (a pipeline whose cache file another thread is writing is kept: its draws were lost), #783 (`VICTORY_SKIP_PIPELINES` in release builds), #465 (shader repair honours the CPU count: a faster first start), #661 (XMA scale tables shared), and switches off by default: #780 `VICTORY_GUARD_IDLE_LDS_READS`, #711 `VICTORY_RAY_EXTENT_MAX`, #385 `VICTORY_LATE_MOST` (default 256 as before), #781 `VICTORY_ALLOCATOR_REMAKE_SPREAD_MS`. The new drivers make the shader and pipeline caches anew once.
- `xmem-v0.1.1-test.26` (07.12.2026): card profiles in the launcher (RX 9000: Series X, Original, FSR 4 and ML frame generation ×2 on the card, no Lossless; RX 6000/6600 XT: Lossless Scaling ×2), named in the profile line. Diagnostics build: `VICTORY_PASS_SAMPLE_SHADERS=1` sums the sampled passes by their shaders (`label stage:hash`, 60 lines), to lay the card's time beside the shaders' sizes. No translator change: the shader and pipeline caches stay.
- `xmem-v0.1.1-test.25` (07.12.2026): `VICTORY_NARROW_WAITS=1` (opt-in): the title's barrier groups wait only for what ran since the list's last wait (compute, draws that store, draws at all), instead of every stage each time (711 of 905 waits a frame drained the draws too). Off by default: nothing changes.
- `xmem-v0.1.1-test.24` (07.12.2026): `VICTORY_ASYNC_QUEUE=1` waits on the card only for the other queue: a wait met by a flight of the waiting queue's own host queue needs none (counted as `same_queue`). test.23 with it: 24.5 fps vs 23.9 base, no crash; the queues waited for each other ~45 times a frame.
- `xmem-v0.1.1-test.23` (07.12.2026): experiment `VICTORY_ASYNC_QUEUE=1` (needs `LEONUESEN_ASYNC_COMPUTE=1`): real async compute. The title's compute lists are recorded as host compute lists and sent to a host compute queue; a join queue that runs nothing signals the one fence in submission order, so landing works as before. Off by default: nothing changes.
- `xmem-v0.1.1-test.22` (07.12.2026): `VICTORY_FLAT_MEMORY=1` (from clankerVI c8589c9, opt-in, in the shader cache key): title memory is read and written through the flat 2 GiB windows of the buffer records, with no page directory entry and no fault note on each access. The first run with it translates all shaders anew.
- `xmem-v0.1.1-test.21` (07.12.2026): measuring switch `VICTORY_MESH_RUN_DROP=1` (wrong pictures, never for play): a mesh execution right after one of the same pipeline is left out, the upper bound of what merging such runs could win. Off by default: nothing changes.
- `xmem-v0.1.1-test.20` (07.12.2026): measuring only: the diagnostics build times direct mesh and compute calls apart from indirect ones (`VICTORY_PASS_SAMPLE=1`: "game: mesh direct", "game: compute direct") and counts mesh runs of one pipeline by length.
- `xmem-v0.1.1-test.19` (07.12.2026): measuring only: the diagnostics build's mesh-run line also tells how many user data words differ between neighbouring mesh calls of one pipeline, and at which positions (to judge merging them into one call).
- `xmem-v0.1.1-test.18` (07.12.2026): measuring tools only, nothing changes in play. `LEONUESEN_BENCH_DIAG=1` runs `--bench` with the diagnostics build (with `VICTORY_PASS_SAMPLE=1` the card time per kind of call); the diagnostics build counts how mesh calls follow each other ("mesh runs per frame"), to judge merging them.
- `xmem-v0.1.1-test.17` (07.12.2026): from xmem: #733 (disjoint compact placed textures are no longer falsely thrown away: a fix for wrong pictures), #720/#723 (no twin copy before a full depth clear or copy overwrites it; `VICTORY_DEPTH_TWIN_SKIP=0` turns it off), #726 (repeated viewports, scissors and topology are not sent again; `VICTORY_RASTER_DEDUP=0` turns it off).
- `xmem-v0.1.1-test.16` (07.12.2026, build cancelled, never released: everything is in test.17): two opt-in shader shortcuts from clankerVI, both off by default and in the shader cache key: `VICTORY_SKIP_MEM_FAULTS=1` (no fault-note branch on title-memory reads) and `VICTORY_SKIP_BUFFER_BOUNDS=1` (no per-access length clamp). clankerVI's direct record slot is not taken: our records' slot hint can be stale (the host checks it), so reading it directly would bind wrong textures.
- `xmem-v0.1.1-test.15` (07.12.2026): bench route **`stand`**: the save as it loads, nothing moved, noon (clock
  stopped) and sunny weather fixed, so runs compare under the same light (without a route the game's time of day
  moves on: the baseline drifted from 25.3 to 21.9 fps over one night). test.12–14: xmem #680 (`VICTORY_RAGE_SETTINGS`),
  #688, #690, #692, #677 (`VICTORY_ROOT_BIND_CACHE`), `VICTORY_CARD_FOR_TITLE_MB`; Lossless Scaling's frames counted
  in the HUD (`LSFG x2: N FPS out`) and in `bench_stats.txt` (`output_average`).
- `xmem-v0.1.1-test.10` (06.12.2026): the bench saves a frame every 30 s along the run (`along-<s>.png`,
  `VICTORY_BENCH_SHOT_EVERY`, 0 = off) and four frames at the end with a **flicker**
  figure in `bench_stats.txt` (mean change between consecutive frames); route `walk` holds the player low after 15 s
  so the ground loads. Measuring switch `VICTORY_WAITS=none|compute` (off by default, artefacts when on): leaves out
  the waits of the title's barriers, or makes them wait for compute only, to bound what they cost.
- `xmem-v0.1.1-test.9` (06.12.2026): **Series S without frame generation** (`LEONUESEN_SERIES_S_FRAMEGEN=1` brings it
  back): it adds no frames there, while its threads and the host FSR feeding it cost a fifth of the frame rate (RX
  6600 XT, standing at the save, two runs each: 20.1/20.1 fps with it, 25.5/25.8 without). **Pad tape**: `--record`
  plays with the saved settings and, from the moment the player is in the world (noon, clear weather, facing north),
  writes the first pad and the start position to `route.tape` in the data folder; `--bench replay` puts the player
  at that start and plays the pad back: walking, running, driving and looking about with the game's own animation
  and collision. Bench route `walk` (test.8): on foot along the drive's road, the camera sweeping.
- `xmem-v0.1.1-test.7` (06.12.2026): the patched FSR 3 frame-generation passes (`bin/fidelityfx/fg-edge`,
  `fg-vehicle`: screen-edge fade and player-vehicle correction, xmem PR #588's) are in the AppImage, built in CI as
  xmem's `setup.sh fsr4` builds them (Linux DXC 1.9.2609, FidelityFX SDK 7539ae8, `tools/build-fsr3-framegen.sh`).
  Before, only the two FidelityFX DLLs were packed: the layer found no passes beside the frame-generation DLL, so
  the vehicle correction was never on and the car's rear smeared with frame generation (the warning went to the
  empty program log). The launcher logs whether the passes are there. `docs/HANDOVER.md` (German) for new sessions,
  `CLAUDE.md` points to it. `--bench [downtown|drive|walk|none] [minutes]`: a measuring run without hands (xmem's
  benchmark over the saved settings, no start window; results in the log folder, `bench-<time>-<route>/`, and in
  the master log as `bench|`), for runs another program starts and reads.
- `xmem-v0.1.1-test.6` (06.12.2026): from xmem's open pull requests (not merged there yet):
  #669 (the shadow cascades' UINT view read as such: a shader fix), #683 (a branch on a compare of scalars takes every
  lane: no dark-blue rectangles behind boats; a shader fix, 1161 of 4003 shaders change, so the pipelines are made
  anew once), #666 (GPU writes kept in texture preludes), #668 (stale sampler records out of view heaps), #671 (null
  buffer UAVs of their handle's kind), #673 (`VICTORY_PAGE_RESERVE_MB`, off), #611 (`VICTORY_GEOMETRY_ON_CARD`: the
  title's streamed geometry copied once to the card), #679 (CAS on the scene `VICTORY_SHARPEN`, night lift
  `VICTORY_AMBIENT_NIGHT`, shadow toe `VICTORY_SHADOW_LIFT`). Start window: Nachschärfen (`LEONUESEN_CAS`, 0 = off; the
  Dark line's `VICTORY_SHARPEN` from the shared settings file is not taken), Experimente: Geometrie auf der Karte
  (`LEONUESEN_GEOMETRY`) and Nachts hellere Schatten (`LEONUESEN_NIGHT_LIFT`: lift 0.5), all off by default.
  Releases run by hand on `xmem` from now on (the drivers from its cache).
- `xmem-v0.1.1-test.5` (06.12.2026): the program logs (`victory-…-run.log`) were empty: the layer logged to its
  standard error only, which reaches nothing through Proton. It now writes `VICTORY_LOG_FILE` as well (victory-core's
  logging), so its lines are in the program log and, as `victory|`, in the master log.
  A new graphics card (the RX 9070 after the RX 6600 XT): quality and console profile go back to Auto, the F1 menu's
  picture settings (its preset and what a preset sets) are dropped, both menu files kept beside as `*.before-<date>`
  (`LEONUESEN_KEEP_SETTINGS=1` keeps everything; the last card is in `~/.config/leonuesen/card.last`).
- `xmem-v0.1.1-test.4` (06.12.2026): quality **Original** in the start window: nothing of the picture cut. No xmem preset
  (the F1 menu's preset and its picture settings are not applied; ray tracing and the FSR mode stay F1's to change),
  the title's own settings (settings.xml as the title had it), the output at the screen's size, FSR 4 Quality on
  Series X. Ray tracing is a switch of its own in the start window (`LEONUESEN_RT=1`), off by default under every
  quality.
  Monitor choice in the start window with two screens or more (`LEONUESEN_SCREEN`, the output's name): full screen
  takes that screen's size and place (`VICTORY_FULLSCREEN_POS`, new in the layer). Auto: the primary screen, else the
  one at the desktop's corner (before: the first xrandr listed, here the right 2560x1080 screen, and the 16:9 one
  got black bars); black bars only by the size full screen really takes. Auto picks it for an RX 9000 with 16 GB and Resizable BAR.
- `xmem-v0.1.1-test.3` (05.12.2026): the light estimate from SlaktarnVI 5177642: it reads the scene's depth plane (0, 688), not the
  stencil plane it took for depth (only views of format 21 or 41 are read); shade by day is held to 8 times the
  estimate (`VICTORY_AMBIENT_MOST`, was 2.2: nearly black shade, then the title's exposure made sun and sky
  glare); no jumps in the slow mean (`VICTORY_AMBIENT_SETTLE` 250,0: turning from a window no longer drops a room
  to black). Frame generation on Series X presents on our own queue (`VICTORY_FIDELITYFX_FRAMEGEN_DIRECT=1`).
  xmem main 8c4e663 taken over: #547 faster shader translation (changes the translator: one pipeline rebuild),
  #554 benchmark routes (run.sh only), #457 speaker filters by shape, #563 in its merged form (the world-draw
  gate replaces the earlier PR version we carried).
- `xmem-v0.1.1-test.2` (05.12.2026): VIctory-xmem `a5c6484` (a batch of merged pull requests, many on the CPU
  side; neutral grey stand-ins for textures not there yet; the structure builder reworked: the pipelines are
  made again once). The light estimate's cells smoothed over time (`VICTORY_AMBIENT_CELL_FOLLOW`, 0.15; from
  SandBar-developer f1e2d77): its light pulsed dark and light about once a second. Dunkle Bereiche up to 2.0.
  Under xmem's presets low and potato the small-object cull stays at 5.0 (`LEONUESEN_MINIMAP_CULL=0`: the
  preset's own): at 12 and 16 the minimap went missing. The title's own frame rate up to 60 (`LEONUESEN_TITLE_FPS`,
  60 by default, 30 as the console, game untouched; c0e66b4 from another session).
- `xmem-v0.1.1-test.1` (05.12.2026): the card recognised and shown with its profile (RDNA4: Series X, Schön, ML
  frame generation); VIctory-xmem pull requests #563, #596, #562, #588; the start window tidied, quality sets the
  title's settings; experiments Speicher-Tuning, VRS, Async Compute; driver builds cached in CI; pipelines key and
  the updater's rebuild notice; the updater takes the highest version; Lossless Scaling the xmem way.
- `xmem-v0.1.0-test.11` (05.12.2026): console profile Auto in the start window (`LEONUESEN_CONSOLE=auto`, the
  default when none is saved): Series X from 12 GB of card memory, Series S below. Lossless Scaling's frame
  generation (`LEONUESEN_LSFG=2|3|4`, start window): lsfg-vk's Vulkan layer on for the run with the user's own
  Lossless Scaling DLL from a Steam library (`LSFGVK_ENV`/`LSFGVK_MULTIPLIER`/`LSFGVK_DLL_PATH`, and the older
  `ENABLE_LSFG`/`LSFG_*`), AMD's frame generation off meanwhile; without the layer the log says so. test.8 measured
  on Series X with FSR 4 Quality and frame generation: 14-22 fps, 28-40 shown.
- `xmem-v0.1.0-test.10` (05.12.2026): frame generation also from the host FSR at the title's own sizes
  (`VICTORY_FSR_HOST=1`; run.rs loads the generator there too, every host upscale already hands it depth and
  motion). On Series S, frame generation from the start window sets `VICTORY_FSR_HOST=1 VICTORY_UPSCALER=7` (the
  title's 720p -> 1080p FSR on the host), experimental: a black scene means frame generation off.
- `xmem-v0.1.0-test.9` (05.12.2026): frame generation from the start window comes with FSR 4 to the output
  (`VICTORY_FSR_4K`, the preset's mode or balanced), which needs the Series X profile; on Series S the log says it
  is off for the run (test.8 measured on Series S: 18-25 fps, VRAM 5.4-6.2 GB and 9 GB in RAM, against 14-20 fps
  on Series X; frame generation never started there, and FSR_HOST does not carry it). The start window's frame
  generation is Aus/2x, and its console hint says what each profile is for.
- `xmem-v0.1.0-test.8` (05.12.2026): VIctory-xmem `8bf4878` (ML frame generation from the driver for RDNA4,
  `VICTORY_FIDELITYFX_FRAMEGEN=4`; the upscaler's exposure switches; a waiting descriptor slot keeps its texture).
  One choice for the picture, "Qualität" at the top of the start window's Grafik tab (`LEONUESEN_QUALITY`): Auto
  (the default) picks VIctory-xmem's preset by the card (16 GB or more with Resizable BAR: high; 10 GB or more,
  or 8 GB with Resizable BAR: medium; else low), Schön/Ausgewogen/Schnell are high/medium/low, Eigene is no
  preset; a preset from F1 or `VICTORY_PRESET` still wins and F1's own settings go over it; the log says which
  and why. A texture upload ahead no longer marks a buffer clean that a draw list refreshed meanwhile (from
  SlaktarnVI after Darner; `VICTORY_AHEAD_MARK_ALL=1`: as before). test.7 measured on an RX 6600 XT 8 GB with
  Resizable BAR, Series X, no preset: 14-20 fps (14-18 driving), the card at 97-99 %, 6.7 GB VRAM, 13 GB in RAM.
- `xmem-v0.1.0-test.7` (04.12.2026): VIctory-xmem `b2449c4` (textures with tight alignment: less VRAM lost,
  upload buffers reused, an allocator race fixed, the title's own 30 fps world rate kept when no frame limit is
  set). Controller only (`VICTORY_PAD_ONLY=1`, on by the launcher, F1 under Misc): while a pad is connected,
  keyboard and mouse do not reach the game; Steam's desktop layout for a Steam Controller sends B as Esc, which
  the one pad turned into the pause menu. F1 also lists `VICTORY_PAD_GENERIC` (0: XInput and Sony pads only).
- `xmem-v0.1.0-test.6` (04.12.2026): VIctory-xmem `0fd7614`: the window glass's blinking dark bands fixed (#189),
  shorter guard holds while memory is remapped (fewer long frames), as many streaming workers as cores (shorter
  waits for reads), card copies turned off early when slower, a first run that learns the pipelines and restarts
  by itself to prepare them (the launcher's restart loop answers it), the F1 menu in sections. Our three switches
  sit in F1's Performance section; `LEONUESEN_WAVE32` is marked experimental.
- `xmem-v0.1.0-test.5` (03.12.2026): three new F1 switches (restart to apply), all off or as before by default:
  `VICTORY_PSO_WAIT_MS` (500|100|25: time a frame waits for pipelines still being made), `VICTORY_TEXTURE_BUDGET_MS`
  (250|50|25: time a frame makes textures once the start's backlog is through), both after clankerVI (which settled
  on 25 ms for hitches while driving), and `LEONUESEN_WAVE32` (RADV's pixel and geometry shaders in waves of 32 on
  RDNA, as clankerVI runs them). VIctory-xmem unchanged since `842767a`.
- `xmem-v0.1.0-test.4` (03.12.2026): VIctory-xmem `842767a` (Proton input fixes and one pad by default,
  presets potato to ultra, RAGE 9 shadow, volumetric, foliage and LOD switches, the menu editing its file in
  place). The launcher: presets from F1 or `VICTORY_PRESET` under the menu's own settings; the menu's state
  (restart, settings it turned off) in `~/.config/leonuesen/xmem/`; the layer's own FSR (`VICTORY_FSR_4K`,
  `VICTORY_FSR_HOST`, frame generation) with AMD's provider in the prefix (Proton's amdxc64.dll, AMD's
  amdxcffx64.dll fetched once with its checksum, FSR4_UPGRADE=1), or turned off for the run when those are
  missing (test.3 stopped at the start with FSR_4K set); the launcher menu's frame generation takes the host
  FSR at the title's own sizes.
- `xmem-v0.1.0-test.3` (02.12.2026): Valve's pads (Steam Controller, Steam Input) left to XInput: read
  as generic HID pads they had the DirectInput layout (the left trigger opened the weapon wheel, B the
  phone); `VICTORY_PAD_VALVE_HID=1` reads them too, `VICTORY_PAD_GENERIC=0` leaves every pad but Sony's to
  XInput. The screen found with xrandr: full screen at its size, the picture at it when smaller than
  1920x1080, black bars when not 16:9. libdrm finds the system's amdgpu.ids. The log beside the AppImage
  is `Leonuesen-xmem-master.log`.
- `xmem-v0.1.0-test.2` (02.12.2026): VIctory-xmem `241c79e` (a copy count that only grew sent every copy
  to the PC's memory after 4 GiB; LOD and cull switches `VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`,
  `VICTORY_VEHICLE_LOD_BIAS`; frame generation with the interface plane; updated RADV and vkd3d patches).
  The launcher: xmem's in-game menu (F1) with its restart, FidelityFX SDK 2.4.0's upscaler and frame
  generation (FSR 3.1 on RDNA 2; the launcher menu's frame generation turns it on), Wine's and
  vkd3d-proton's own log lines off (`LEONUESEN_VERBOSE=1`), a warning below 12 GiB of free RAM.
- `xmem-v0.1.0-test.1` (01.12.2026): VIctory-xmem `37bb30f`, first package.

## Deutsch

Dieser Zweig ist **VIctory-xmem** von lobomfz und Mitwirkenden, unverändert übernommen, und mit
dem Leonuesen-Launcher zu einem AppImage für **SteamOS** gepackt: gepatchter RADV (Mesa 26.3.1)
im AppImage, gepatchtes vkd3d-proton, eigenes Prefix und eigene Caches, Spielstände und
Einstellungen geteilt. Releases sind Vorabversionen (`xmem-v…-test.N`), die der normale
Updater nie anbietet. Resizable BAR im BIOS einschalten.

License: GPL-3.0-or-later, as VIctory and VIctory-xmem. Credits: see `README.md` (xmem's own).
