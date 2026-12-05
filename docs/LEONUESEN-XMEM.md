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

Releases are **pre-releases** named `xmem-vX.Y.Z-test.N`, built from the branch
`xmem-release/<tag>` (`.github/workflows/xmem-appimage.yml`). The normal Leonuesen AppImage never
offers them; the xmem AppImage updates only from them.

Settings of this line (from xmem's `run.sh`, changed for an RX 6600 XT): ray tracing off
(`VICTORY_BVH_BUILDER=1` turns it on), 1920x1080 output (`VICTORY_OUTPUT`), borderless fullscreen
with `LEONUESEN_FULLSCREEN=1`. **Resizable BAR** should be on: without it the title's memory stays
in RAM and the card reads it over the bus.

## Versions

- Next (prepared, not released): the light estimate's cells smoothed over time (`VICTORY_AMBIENT_CELL_FOLLOW`,
  0.15 unset, 1 as before; from SandBar-developer f1e2d77): the stand-in for the indirect light pulsed dark and
  light about once a second with the eye still. The start window's Dunkle Bereiche goes to 2.0 (was 1.4). Seen in
  test: with xmem's preset low (or potato) the minimap was missing; not with none or medium (VICTORY_SMALL_CULL
  12 or the world distance scale, to be found).
- Next, also prepared: the card is recognised (name, memory, Resizable BAR, generation) and shown in the start
  window with the profile Auto makes of it (console, quality, frame generation). RDNA4 (RX 9000, e.g. RX 9070
  16 GB): Series X and Schön by Auto, and frame generation from the start window is the driver's ML generator
  (`VICTORY_FIDELITYFX_FRAMEGEN=4`, which falls back to FSR 3.1's when Proton does not offer it).
- Next, also prepared: VIctory-xmem pull requests #563 (the render-target reserve settles at Series S's 720p: about
  1.8 GB of VRAM were held back for nothing), #596 (`VICTORY_RESIDENCY_STICKY`, `VICTORY_KICK_SPLIT`), #562
  (streamed pages and the seen moves), #588 (frame generation keeps the player's vehicle steady). The start window
  tidied for the xmem line: Grafik has Qualität (which now sets the title's own settings too: Schön as the title
  has them, Ausgewogen fewer objects, Schnell fewest; Eigene shows the single rows), Anzeige, Dunkle Bereiche,
  Spiegelungen, FPS-Anzeige; Leistung has the console profile, frame generation, Lossless Scaling, the frame limit
  and three experiments: Speicher-Tuning (#596's switches), VRS and Async Compute (the title's own switches in
  settings.xml). The old line's rows that do nothing here (sharpening, the layer's figures, where the card reads
  the title's memory, the upscaler, uploads) are gone.
- Next (bundled, prepared on the `xmem` branch, not released yet): the RADV and vkd3d-proton builds cached in CI by
  their inputs (version, patches, build script), so a release whose drivers did not change ships the same binaries
  (test.6/7/8/11 each had new build IDs); a pipelines key in each AppImage and in the release notes (the
  translator's source, the layer's pipeline and shader cache code, the RADV and vkd3d-proton binaries), and the
  updater says whether an update remakes the pipelines; Lossless Scaling FG through xmem's own lsfg-vk support
  (`LSFGVK_PROFILE`, so victory.exe sets `VICTORY_LSFG=1`, keeps the layer out of its pipeline workers and the
  prepared pipelines keep their key; test.11's `LSFGVK_ENV` alone remade every pipeline). VIctory-xmem updates
  gathered, about one a day. The updater takes the newest xmem release by its version, not the first in GitHub's
  list (which orders one day's releases by tag name: test.9 before test.11, so test.10 and test.11 were not
  offered); the next release is xmem-v0.1.1-test.1, which test.10 and test.11's updaters also find first.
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
