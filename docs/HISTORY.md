# Leonuesen Dark – history and every setting / Verlauf und alle Einstellungen

**English** · [Deutsch](#deutsch)

## English

Leonuesen Dark runs an Xbox Series title on Linux and SteamOS through Proton, packed as a single AppImage. No game
files are included.

### Status

Test builds (current: v0.9.0-test.26). Test system: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR off),
32 GB RAM plus 32 GiB swap, SteamOS, Proton Experimental, Steam Controller.

Measured on that system at 1920×1080, ray tracing off:

- The title starts, loads quickly and reaches gameplay; sound plays without faults; long sessions run without a crash.
- v0.9.0-test.12: 12 to 16 frames a second in play, never under 8; cutscenes run smoother (v0.9.0-test.9: 10 to 12;
  v0.9.0-test.7: 8 to 11; v0.9.0-test.5: under 1). The intro video plays in order, mouths move in cutscenes, and
  faces no longer look waxy.
- The measuring run of v0.9.0-test.12 shows the processor as the limit, not the graphics card: the thread that
  prepares each submission needed about 70 ms a frame, the card alone about 29 ms. The largest part was 172 MB a
  frame sent up to the copies on the card, 152 MB of them of the title's 174 MB heap, of which only some 28 MB had
  changed.
- v0.9.0-test.13 sends a block the title wrote whole once and afterwards only the bytes that changed: 35 to 45 MB a
  frame go up instead of 90 to 180, and scenes of 3,000 to 4,500 draws run at 13.4 instead of 11.9 frames a second
  (13 to 17 on the boat). Its measuring run shows what limits now: the comparing of those blocks (170 MB a frame for
  under 1 MB changed), waits for the guards' lock, and the title's recording threads (32,000 list calls a frame).
- v0.9.0-test.14 guards quiet blocks again early and lets busy ones rest longer (measured against each other in the
  measuring run, A/B phases every 30 s), holds reflections to the light around (a strange shine on eyes), lets the
  picture's sliders work while the game runs, and gives the start window and the F1 menu tabs. In play it runs at
  13 to 18 frames a second, mostly 15 to 18; the comparing of blocks fell from about 200 to 27 to 47 MB a frame.
- v0.9.0-test.15 shows the frame rate and frame time in the picture, switched on and off from the F1 menu while the
  game runs. Its logs had shown textures waiting for 30 to 50 seconds whenever the game's render targets grew a little
  (a new place, a cutscene): 1.7 to 1.9 GB of the card were then held back for targets that never came, and textures
  idle for 1.5 s were let go (5.2 GB let go in a play, 1.7 GB of it made again: faces and trees late). Targets that
  grow again now hold back at most 512 MB, and copies of the title's buffers may take 1.25 GB of the card instead of
  1 GB. The measuring run also times the parts inside the recording of draws. Faces now turn sharp sooner.
- v0.9.0-test.16 widens the overlay to the card's load, the processor's share and the layer's preparing per frame, the
  card's memory against its budget and the PC's memory. Textures no longer wait in the first world's first 40 seconds
  (the cutscene before the boat mission showed flat, untextured people where the scenes cut): with the Series S
  profile 1.8 GB instead of 3 GB are held back for the first render targets (measured 1.2 to 1.4 GB). An update now
  restarts cleanly. The measuring run lists every thread's processor time and times the binding of descriptor tables
  in parts: in v0.9.0-test.15 the process ran about 430 ms of processor time a frame on all threads at 60 ms a frame,
  two thirds of the recording threads' time in binding descriptor tables (13 to 15 µs each, 7,000 to 12,000 a frame).
- v0.9.0-test.17 is v0.9.0-test.16 that also starts cleanly after an update made by an older build.
- v0.9.0-test.18 drops the refreshes of copies already known to copy nothing before the kernel is asked about them
  or a thread is woken, also when there are many (after Dark VIctory 4ecf4d95). In v0.9.0-test.15's measuring run
  6,757 of 7,775 refreshes a frame copied nothing, and refreshes took 18.4 ms of the preparing thread's frame. It also
  took in Dark VIctory's texture and memory work of 28 November, with which faces looked waxy and shiny again.
- v0.9.0-test.19 takes that merge back out (the picture of v0.9.0-test.17) and keeps the dropped refreshes. It sets the
  title's own graphics settings to the low values of Dark VIctory's validated Series S profile (fewer objects and less
  grass at a distance, no damage models, motion blur, particle shadows or screen-space water reflections): every draw
  costs the layer processor time, and the frame waits for the processor, not for the card. The start window and F1
  menu switch it under Grafik → Spielgrafik (Leistung or Wie das Spiel; after a restart).
- v0.9.0-test.20 turns FidelityFX frame generation on by default: it ran under Proton since v0.9.0-test.11, and in the
  measuring runs of v0.9.0-test.19 it added as many generated frames as were rendered (11 and 11 a second in the
  slower diagnostics build). The frame rate shown is Steam's performance overlay again (MangoHud, on by default), which
  also counts generated frames; the layer's own figures are under F1 → Layer-Details. The low settings go a step
  further (objects and grass at a distance, bloom, depth of field, film grain and light shafts where the title has
  them as a switch), and the mip bias of v0.9.0-test.19 is put back: with it, a face showed noise where a texture
  level was read before it had streamed in. The measuring run times the parts of building fresh descriptor tables.
- v0.9.0-test.21 sharpens the picture with frame generation too: the compositor, which sharpened before, is not on the
  way to the screen then, so F1 → Schärfe goes to FSR's own sharpening (while the game runs). Textures at an angle are
  filtered sharper (anisotropic filtering 4, the title had 0) and small objects are culled a little sooner. The
  recording threads hand the resources they let go over together instead of one by one under a shared lock (tens of
  thousands a frame on five threads). FSR 3.1 already upscales the title's 1280×720 to 1920×1080 (the title picks
  that size; the RX 6600 XT has no FSR 4).
- v0.9.0-test.22 adds a lowest level for the title's graphics and makes it the default: objects switch to their
  simpler forms sooner, less grass, small objects left out sooner, decorations at a lower resolution. Its measuring
  runs had shown the frame time growing by about 30 ms a frame for every 1,000 draws, and the open world has 3,000 to
  6,000. F1 → Grafik → Spielgrafik: Maximal, Leistung (v0.9.0-test.21's values) or Spiel. In normal play with frame
  generation v0.9.0-test.21 and test.22 ran at 14.4 to 14.5 rendered frames a second on average (about 29 shown), 30 to
  38 shown in quieter scenes.
- v0.9.0-test.23 gives the copies of the title's memory and what comes back from the card more threads (8 each): the
  seconds under 10 frames were scene cuts with 46 ms of copies a frame against 22 ms in the fast ones, while the
  processor was 61 to 68 % busy. The measuring run no longer times the card's passes, which made it draw a boat whole
  that normal play drew half black.
- v0.9.0-test.24 takes back the two changes that came with the faults in the picture since v0.9.0-test.18 and
  v0.9.0-test.19 (coloured noise on faces, a boat half black and without its floor in normal play): the refreshes known
  to copy nothing are sorted out after the write watch is asked again, as up to v0.9.0-test.17, and the title's damage
  models stay as the title has them. Anisotropic filtering goes from 4 to 8. Spielgrafik Maximal goes a step lower
  (objects' simpler forms and grass sooner still): the shootout after the boat had 6,000 to 6,700 draws a frame.
- v0.9.0-test.25 keeps textures on the card longer: the measuring run of v0.9.0-test.24 stood at the card's budget from
  its second minute on and let go of 20.6 GB of textures, 9.0 GB of which it had to make and upload again (blocks of
  texture popping in and out while driving). The sweep begins at 90 % of the budget (was 88 %), takes down to 88 % (was
  85 %) and, past 95 %, only what was idle 3 s (was 1.5 s). A slot of the title's own tables that a list's draws read
  again, unchanged and with nothing changed in the list since, is not gone through again (30,000 a frame in the open
  world). Spielgrafik Maximal and Leistung put the title's compute work on its graphics queue (fewer submissions for
  the layer to prepare and wait for; the boat drawn half black came and went with the timing between the queues) and
  let the title stream 10 texture levels a frame (was 5, made for 30 frames a second).
- v0.9.0-test.26 makes frames of its own between the title's (F1 and launcher: Frame-Generierung 3x or 4x; FSR 2x stays
  the default): the last two pictures, block matching per 16x16 pixels and a frame blended along the vectors, shown
  evenly by a thread of its own about one frame behind (after LakuenRecomp's built-in frame interpolation). A graphics
  menu sets the title's settings one by one (detail at a distance, grass, small objects, texture levels a frame,
  screen-space reflection samples, water reflections, anisotropic filtering; at the next start). Placed views leave out
  the description words the title does not write: after half an hour their table was full and every view stayed for the
  run (millions of entries, gigabytes of memory, the frame rate falling), from VIctory-AMD and project-flamingo. Speakers
  in the world (phone calls, TVs) and reverb are heard, the room light drops violet garbage of its probes, and
  screen-space reflections and lens flares are back at the title's own quality (speckled floors, green dots in rain).

Known open problems, being worked on:

- Some faces (a baby's) show black at times; v0.9.0-test.13 makes textures due again that were uploaded before their
  data had arrived. Characters' eyes shone strangely; v0.9.0-test.14 holds reflections to the light around.
- Trees vanish and come back in some cutscenes; a stray artifact shows at times.
- The lighting of rooms is somewhat bright and the picture grainy.
- 30 frames a second are not reached yet. After the uploads, the next costs of the preparation are the refreshes of
  the copies, the descriptor records the title copies into its heap, and the write watch.

### Base

This line builds on **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** (through the fork
[elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) by
darksidexc, a fork tuned for the Radeon RX 6600 (8 GB, RDNA2): on Windows with an i7-14700KF and 24 GB it reports about
10 fps in the map on the Series S profile with FidelityFX. It builds on avatarmanz/VIctory-7900XTX, fxceless/victory-fork,
DexNom, Belobug, myokex/victory-amd, cool_fox and **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**. Its own
README, with every credit and its measurements, is kept in
[docs/dark/README-upstream.md](dark/README-upstream.md). All rendering work belongs to its authors.

Taken over for Proton: from **cool_fox** the pipeline library under Proton, the rescue of dead pipeline workers, the
write watch in pieces, placeholders for reserved memory and the texture pool's reserve; from **simon0302010** the
translator's single back edge per loop and the large stack for pipeline workers; from
**[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** (Kyle Soderlund, after fxceless/victory-fork#798)
the title's own upscaler on the Series S profile, through code patches checked against the known build, and the video
planes that are hashed at every look (the intro video in order); from
**[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** 16-bit values through a table's views as they
are (mouths that move, #927) and textures made due again after reads into their pages (black faces).

### What this line adds

**AppImage launcher**

- A start window before the game: the game folder and the title's executable (change them there), whether the shader
  cache is current, an available update with one button, the picture and speed settings, and **Spielen** (play) or
  **Messen** (a measuring run with the diagnostics build and the master log). The shader prebuild and an update's
  download show their progress in a window of the same look; no terminal window opens for them
  (`LEONUESEN_TERMINAL=1`: one all the same; `LEONUESEN_NO_LAUNCHER=1`: dialogs and terminal as before).
- Finds Proton in Steam, asks once for the game folder and the title's executable, and writes a complete master log
  of every start.
- Checks this repository's own releases at start and offers the update: download, SHA-256 check, replace, restart.
- Sets the fork's validated settings from `scripts/play.ps1` (Series S, with FidelityFX from the data folder's
  `fidelityfx/`) plus the settings this line measured under Proton, each only if not already set.
- Prebuild with progress: after an update or when the game files changed, every program of the shader pack is
  translated into the shader cache (`victory shaders`); at every start the host pipelines that earlier runs drew with
  are made before the title starts (`victory warm`). Progress shows as a bar in the terminal and a window.
- A wineserver that keeps memory views in a tree (Wine bug 60868), built in CI from the Wine of Proton Experimental
  ([packaging/wineserver](../packaging/wineserver/README.md)). The launcher runs Proton through a copy of its folder made
  of hard links with that wineserver, checks once per Proton version that the two fit, and otherwise keeps Proton's own.
- `VICTORY_POOL_NO_ASSERT=1` (from mangrove, after WalliceCariasPerussio) turns the title's stop on a full pool
  (7–8 minutes into the opening scene, VIctory #698) into the allocator's own null return.
- A Mesa shader cache of its own up to 16 GiB and Microsoft's `d3dcompiler_47.dll` for the layer's own helper shaders.
- Every 5 s while the title runs, the log records the graphics card's load, clocks, PCIe link, video memory and power,
  the processor's load, the wineserver and the busiest threads.

**F1 menu**

A window of its own over the running game, with kdialog or zenity as a fallback: display (window or fullscreen),
frame-rate overlay, dark areas, console profile, where the graphics card reads the game's memory, the upscaler (the
game's own or FidelityFX), how uploads to the card go (changes or whole blocks), frame generation, a measuring run (restarts once with the diagnostics build and the graphics card's time per kind of pass in the log),
plus back, restart the game and quit. Each setting says when it takes effect; the choices are kept in
`~/.config/leonuesen/menu.conf`.

**Fixes in the layer for Proton**

- Pipeline workers that die under Wine are noticed, and their pipelines are made again on a thread with a large stack;
  no frame waits for a pipeline that takes long. Pipelines are kept in a pipeline library that vkd3d-proton accepts.
- The translator gives every loop a single back edge: six compute programs whose translation crashed the workers
  are made now.
- Pipelines the driver refused are noted per translator and driver; the warm-up skips them and gives one pipeline
  a minute at most.
- The title's memory is copied for the graphics card instead of read in place over the PCIe bus, which without
  Resizable BAR made the card wait about 950 ms a frame. By default the copies from 64 KiB live on the card.
- The copy into the back buffer runs in order with the present, so a present cannot show an older frame.
- Under Wine the plan for video memory leaves 512 MB for Proton and the desktop, and textures may fill 97 % of it;
  the room kept for render targets shrinks to 256 MB once they have stopped growing for 30 s; small cards keep a
  tenth of the texture budget in reserve.
- Dynamic descriptor slots go back when the card has run their submission, not three frames later with the host
  list.
- Less of Wine's memory lock: the write watch works in pieces of 8 MiB, and memcmp compares 16 bytes a step (SSE2).
- The log counts the descriptor slots made per draw and those refused, says why draws did not run (no host
  pipeline yet, which one; ray-tracing builder; not bound), and how the room for textures is counted.
- More threads refresh the copies beside the submitting thread (half the processor's threads less two, 4 to 8).
- A block of the title's memory that rests open after a write (fewer protection changes under Wine) goes up to the
  card whole once and then only by the dwords that changed, instead of whole at every refresh of its rest
  (`VICTORY_REST_DIFF`).
- With a gamepad connected, keys Steam's desktop layout types for its buttons (B as Esc) are left out, so B no longer
  opens the pause menu as well; while the pad is in use the keyboard does not press the stand-in pad's buttons (the
  arrow keys Steam types for a Steam Controller's stick opened the phone).

### Use

1. Download `Leonuesen-Dark-x86_64.AppImage` from the latest release and make it executable.
2. Start it with a double-click or from a terminal: the start window opens.
3. On the first start, choose the game folder there; set the picture and speed settings if you like.
4. Press **Spielen** to play or **Messen** for a measuring run; an update shows there with its own button.
5. Press **F1** in the game's window for the settings menu while playing.

Series X profile instead of Series S:

```sh
LEONUESEN_CONSOLE=series-x ./Leonuesen-Dark-x86_64.AppImage --run
```

Commands: `--setup`, `--prebuild`, `--run`, `--capture` (diagnostics build: saves frames 1, 2, 4, 8 … as PNG),
`--diag` (diagnostics build: the graphics card's time per kind of pass in the log), `--update`, `--report`, `--log`,
`--version`, `--help`.

### Settings

| Setting | Effect |
| --- | --- |
| `LEONUESEN_CONSOLE=series-x\|series-s` | Console profile; default Series S, the fork's validated profile, upscaled with FidelityFX |
| `LEONUESEN_FULLSCREEN=1` | Borderless fullscreen; default a window of at most 1600×900, the picture stays 1920×1080 |
| `VICTORY_FPS=1` | F1 → Layer-Details: the layer's own overlay (not drawn with frame generation) with frame rate and frame time, the card's load, the processor's share (CPU) and the layer's preparing per frame (PREP), the card's memory in use against the budget the system gives the game (VRAM), and the PC's memory (RAM); also in the menus as FPS-Anzeige, it takes effect while the game runs |
| `LEONUESEN_HUD=0` | Without Steam's performance overlay (MangoHud, on by default if installed; F1: FPS-Anzeige) |
| `LEONUESEN_FPS_LIMIT=<20\|24\|30>` | Frame limit through MangoHud (F1: Bildratenbegrenzung, from v0.9.0-test.36; 0 or unset: none): pictures shown a second, generated ones counted, evenly spaced; needs MangoHud's layer |
| `LEONUESEN_TITLE_FPS=60\|30\|game` | The title's own frame rate (desiredFPS, frameRateLimit in its settings.xml; from xmem v0.1.2): 60 by default, so it may run past 30; 30 as on the console; game leaves both as the title has them. Takes effect at the next start |
| `VICTORY_TARGETS_GROWTH_MB=<MB>` | Video memory held back for render targets that grow again after a world's have settled (512; 0: the full room, as up to v0.9.0-test.14) |
| `VICTORY_CARD_ROOM_FOR_TARGETS_MB=<MB>` | Video memory held back for a world's first render targets (1,792 with the Series S profile, else 3,072) |
| `LEONUESEN_GRAPHICS=maximal\|performance\|game` | The title's own graphics settings at their lowest values (`maximal`, default), at the low values of the validated Series S profile (`performance`) or as the title had them (`game`); takes effect at the next start |
| `LEONUESEN_ASYNC_COMPUTE=1` | With `maximal` and `performance`: the title's compute work on a queue of its own, as the title has it (from v0.9.0-test.25 on its graphics queue) |
| `VICTORY_TEXTURE_CHURN=1` | Textures let go from 88 % of the video memory budget down to 85 %, past 95 % after 1.5 s idle, as up to v0.9.0-test.24 |
| `VICTORY_OWN_READY_ONCE=0` | Every slot of the title's own tables gone through at every draw, as up to v0.9.0-test.24 |
| `VICTORY_QUICK_GUARD=0` | Every look at guarded title memory takes the guards' lock for itself, also when it changes nothing, as up to v0.9.0-test.31 |
| `LEONUESEN_SYSTEM_MESA=1` | The system's Vulkan driver, as up to v0.9.0-test.38 (from test.39 the AppImage carries RADV from Mesa 26.3.1, packaging/mesa) |
| `VICTORY_AHEAD_SMALL=0` | A submission's merged write-watch askings may span up to 1 GB, as up to v0.9.0-test.37 (from test.38 they stop at 8 MB: runs that reached unwatched memory were refused whole; darksidexc 2a8d10b) |
| `VICTORY_STORE_BESIDE=0` / `VICTORY_OPEN_ONE_VIEW=1` | Series S profile as up to v0.9.0-test.37: a faulting store opens its block, and a write opens one view of its page (from test.38 the store goes beside the guard and a write opens every view; darksidexc 79defa6) |
| `VICTORY_GUARD_OUTSIDE=0` | A refresh makes the blocks it took read-only under the guards' lock, as up to v0.9.0-test.36 (from test.37 with the lock let go, after the gap that lost a write with it was found: a block opened meanwhile was noted clean) |
| `VICTORY_GUARD_BATCH=1` | A submission guards the view memory its refreshes took in one go (FoxHound PR #80; on in v0.9.0-test.35 only, off again from test.36 after a run that hung; each refresh guards its own range) |
| `VICTORY_ASK_FIRST=0` | A submission asks the write watch only after its first steps are given to the card, as up to v0.9.0-test.35 (from test.36 the asking begins on a thread of its own beside them, FoxHound 1af17ab, VIctory-NVIDIA edbf86e8) |
| `VICTORY_STALL_REPORT=0` | No stall report (from v0.9.0-test.36: when no picture came for 8 s, and again at 20 s, the log lists the layer's work still open, by thread) |
| `VICTORY_FIRST_USE_KEEPS_EPOCH=1` | A texture's first use in a list leaves what was made ready in it as it is (on in v0.9.0-test.32 only: flicker and black textures in the open world) |
| `VICTORY_REST_FRAMES=1` | The rest of guarded blocks the title writes again and again goes by the title's frames (on in v0.9.0-test.33 only: four times the bytes copied a frame) |
| `LEONUESEN_OWN_WITH_FSR=1` | Started with the layer's own frames in between (2x to 4x), FidelityFX's swap chain is set up too, for switching to FSR while the game runs, as from v0.9.0-test.27 to test.33 (the title then upscales with FidelityFX) |
| `VICTORY_INTERP_TRUST=<x>` | Own frames in between: up to which mean luma difference a block's vector is taken (0.08 in v0.9.0-test.33 only, artefacts around the character); past it the nearer real frame is shown (0, default: every vector) |
| `VICTORY_INTERP_UI=0` | With the layer's own frames in between, the overlay plane (HUD, minimap) goes to FidelityFX's swap chain and comes and goes with every frame of ours, as in v0.9.0-test.29 and test.31 |
| `LEONUESEN_FRAMEGEN=0` | Without FidelityFX frame generation (on by default since v0.9.0-test.20 when the FidelityFX files are there; takes FidelityFX as the upscaler) |
| `LEONUESEN_FRAMEGEN=3\|4`, `VICTORY_INTERP=<2..4>`, `VICTORY_INTERP_RADIUS=<n>` | The layer's own frames in between: 3 or 4 frames shown for each of the title's (from v0.9.0-test.26), searched within n quarter-size texels (12: 48 pixels) |
| `LEONUESEN_CUSTOM=1` with `LEONUESEN_LOD`, `LEONUESEN_GRASS`, `LEONUESEN_CULL`, `LEONUESEN_TEXSPEED`, `LEONUESEN_SSRO`, `LEONUESEN_WATER=low\|high`, `LEONUESEN_ANISO` | The title's settings one by one over the Spielgrafik step (lodScale, grassLod, smallCullThreshold, maxTexUpgradesPerFrame, ssroSampleCount, water reflections, anisotropicFiltering; F1: Eigene Werte) |
| `VICTORY_OWNERLESS_VIEWS=<n>` | Table entries of placed views kept at most (1,048,576; 0: all, as up to v0.9.0-test.25) |
| `LEONUESEN_UPSCALER=game\|fsr` | The title's own upscaler on the Series S profile (`game`, default: less title memory copied and copied back) or FidelityFX (`fsr`, as before) |
| `VICTORY_SHARPEN=<0..1>`, `VICTORY_AMBIENT_REFLECT=<part>` | Sharpening of the picture (0.5; 0: off) and how much of the light around reflections may hold (0.5; 0: the game's); both also in the menus, and they take effect while the game runs |
| `LEONUESEN_UPLOAD=diff\|whole` | Blocks the title wrote go up by what changed (`diff`, default since v0.9.0-test.13) or whole at every refresh while they rest open (`whole`, as up to v0.9.0-test.12, if lighting or geometry misbehave) |
| `LEONUESEN_FIDELITYFX=<folder>` | Folder with the PC FidelityFX loader; default the data folder's `fidelityfx/` |
| `LEONUESEN_BUFFERS=card\|copies\|ps1` | Where the graphics card reads the title's memory: copies made with each submission, those from 64 KiB on the card (`card`, default); the same copies all in the PC's memory (`copies`); or in place as in `play.ps1` (`ps1`), which makes the card wait on the PCIe bus |
| `LEONUESEN_ASYNC_PRESENT=1` | The copy into the back buffer as a flight of its own, as in `play.ps1` (off by default: the intro video stepped back and forth with it) |
| `VICTORY_CARD_MARGIN_MB=<MB>` | Video memory left free for Proton and the desktop (default 512) |
| `VICTORY_AMBIENT_FOLLOW=<share>` | How fast the stand-in for the indirect light follows what it sees, per frame (default 0.3; 1: at once) |
| `VICTORY_PAD_ECHO=0` | Every key counts, also those Steam types for a gamepad's buttons |
| `LEONUESEN_WARM_ALL=1` | Builds every pipeline the title created before the start, not only those it drew with (takes much longer) |
| `LEONUESEN_PROTON=<path>` | A Proton script or Wine binary to use instead of the one found in Steam |
| `LEONUESEN_STOCK_WINESERVER=1` | Proton's own wineserver instead of the bundled one |
| `LEONUESEN_POOL_ASSERT=1` | Keeps the title's pool stop |
| `LEONUESEN_NO_UPDATE=1` | No update check at start |
| `LEONUESEN_NO_LAUNCHER=1`, `LEONUESEN_TERMINAL=1` | No start window (dialogs and terminal as before); a terminal window beside the start window |
| `LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1` | More output in the log; Proton's own log |
| `VICTORY_*` | Passed through; wins over the defaults |

Logs: `~/.local/share/leonuesen/logs`. Caches: `~/.local/share/leonuesen/cache-dark`.

### License

GPL-3.0, as VIctory and the forks it builds on (see [LICENSE](../LICENSE)). The bundled wineserver is built from Wine
(LGPL-2.1-or-later) plus the view-tree change described in [packaging/wineserver](../packaging/wineserver/README.md).

---

## Deutsch

Leonuesen Dark startet einen Xbox-Series-Titel unter Linux und SteamOS über Proton, verpackt als ein einziges
AppImage. Spieldateien sind nicht enthalten.

### Stand

Testbuilds (aktuell: v0.9.0-test.26). Testsystem: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR aus),
32 GB RAM plus 32 GiB Swap, SteamOS, Proton Experimental, Steam Controller.

Gemessen auf diesem System bei 1920×1080, Raytracing aus:

- Der Titel startet, lädt schnell und erreicht das Gameplay; der Ton läuft fehlerfrei; lange Sitzungen laufen ohne
  Absturz.
- v0.9.0-test.12: 12 bis 16 Bilder pro Sekunde im Spiel, nie unter 8; Zwischensequenzen laufen flüssiger
  (v0.9.0-test.9: 10 bis 12; v0.9.0-test.7: 8 bis 11; v0.9.0-test.5: unter 1). Das Intro-Video läuft in der richtigen
  Reihenfolge, die Münder bewegen sich in Zwischensequenzen, und Gesichter wirken nicht mehr wachsig.
- Der Messlauf von v0.9.0-test.12 zeigt den Prozessor als Grenze, nicht die Grafikkarte: Der Thread, der jede
  Übergabe vorbereitet, brauchte etwa 70 ms pro Bild, die Karte allein etwa 29 ms. Der größte Posten waren 172 MB pro
  Bild, die zu den Kopien auf der Karte hochgeladen wurden, 152 MB davon vom 174-MB-Heap des Titels, von dem sich nur
  etwa 28 MB geändert hatten.
- v0.9.0-test.13 schickt einen Block, den der Titel beschrieben hat, einmal ganz und danach nur noch die geänderten
  Bytes: 35 bis 45 MB pro Bild gehen hoch statt 90 bis 180, und Szenen mit 3.000 bis 4.500 Zeichenbefehlen laufen mit
  13,4 statt 11,9 Bildern pro Sekunde (13 bis 17 auf dem Boot). Sein Messlauf zeigt, was jetzt begrenzt: das
  Vergleichen dieser Blöcke (170 MB pro Bild für unter 1 MB Änderungen), Wartezeiten auf die Sperre der Guards und
  die Aufnahme-Threads des Titels (32.000 Listenaufrufe pro Bild).
- v0.9.0-test.14 schützt ruhige Blöcke früher wieder und lässt viel beschriebene länger offen (im Messlauf
  gegeneinander gemessen, A/B-Phasen alle 30 s), begrenzt Spiegelungen auf das Umgebungslicht (seltsam glänzende
  Augen), lässt die Bildregler im laufenden Spiel wirken und gibt Startfenster und F1-Menü Reiter. Im Spiel läuft er
  mit 13 bis 18 Bildern pro Sekunde, meist 15 bis 18; das Vergleichen der Blöcke fiel von etwa 200 auf 27 bis 47 MB
  pro Bild.
- v0.9.0-test.15 zeigt Bildrate und Frametime im Bild, im laufenden Spiel über das F1-Menü ein- und ausschaltbar.
  Seine Logs hatten gezeigt, dass Texturen 30 bis 50 Sekunden warteten, sobald die Render-Targets des Spiels ein wenig
  wuchsen (ein neuer Ort, eine Zwischensequenz): Dann wurden 1,7 bis 1,9 GB der Karte für Targets freigehalten, die
  nie kamen, und Texturen, die 1,5 s unbenutzt waren, wurden freigegeben (5,2 GB in einer Sitzung, 1,7 GB davon neu
  gemacht: Gesichter und Bäume kamen spät). Wachsen die Targets erneut, werden jetzt höchstens 512 MB freigehalten,
  und Kopien der Puffer des Titels dürfen 1,25 GB der Karte belegen statt 1 GB. Der Messlauf misst zudem die Teile
  innerhalb der Aufnahme von Zeichenbefehlen. Gesichter werden jetzt schneller scharf.
- v0.9.0-test.16 erweitert die Anzeige um Grafikkarten-Last, Prozessor-Anteil und die Vorbereitungszeit des Layers pro
  Bild, Grafikspeicher gegen sein Budget und Arbeitsspeicher. Texturen warten nicht mehr in den ersten 40 Sekunden der
  ersten Welt (die Zwischensequenz vor der Bootsmission zeigte flache, untexturierte Figuren, wo die Szenen schnell
  wechseln): Mit dem Series-S-Profil werden 1,8 statt 3 GB für die ersten Render-Targets freigehalten (gemessen 1,2 bis
  1,4 GB). Ein Update startet jetzt sauber neu. Der Messlauf listet die Prozessorzeit jedes Threads und misst das
  Binden der Deskriptor-Tabellen in Teilen: In v0.9.0-test.15 lief der Prozess auf allen Threads etwa 430 ms
  Prozessorzeit pro Bild bei 60 ms pro Bild, zwei Drittel der Zeit der Aufnahme-Threads im Binden von
  Deskriptor-Tabellen (13 bis 15 µs je Tabelle, 7.000 bis 12.000 pro Bild).
- v0.9.0-test.17 ist v0.9.0-test.16, das auch nach einem Update durch einen älteren Build sauber startet.
- v0.9.0-test.18 verwirft Auffrischungen von Kopien, die bekanntermaßen nichts kopieren, bevor der Kernel dazu
  gefragt oder ein Thread geweckt wird, auch wenn es viele sind (nach Dark VIctory 4ecf4d95). Im Messlauf von
  v0.9.0-test.15 kopierten 6.757 von 7.775 Auffrischungen pro Bild nichts, und die Auffrischungen kosteten den
  vorbereitenden Thread 18,4 ms pro Bild. Dazu kam die Textur- und Speicherarbeit von Dark VIctory vom 28. November,
  mit der Gesichter wieder wächsern und glänzend aussahen.
- v0.9.0-test.19 nimmt diesen Merge wieder heraus (das Bild von v0.9.0-test.17) und behält die verworfenen
  Auffrischungen. Er stellt die eigenen Grafikeinstellungen des Titels auf die niedrigen Werte aus Dark VIctorys
  geprüftem Series-S-Profil (weniger Objekte und Gras in der Ferne, keine Schadensmodelle, Bewegungsunschärfe,
  Partikelschatten oder Bildschirm-Wasserspiegelungen): Jeder Zeichenbefehl kostet den Layer Prozessorzeit, und das
  Bild wartet auf den Prozessor, nicht auf die Karte. Startfenster und F1-Menü schalten das unter Grafik → Spielgrafik
  (Leistung oder Wie das Spiel; nach einem Neustart).
- v0.9.0-test.20 schaltet FidelityFX-Frame-Generierung standardmäßig ein: Sie lief unter Proton seit v0.9.0-test.11,
  und in den Messläufen von v0.9.0-test.19 kamen so viele erzeugte Bilder dazu wie gerenderte (11 und 11 pro Sekunde
  im langsameren Diagnose-Build). Die Bildrate zeigt wieder Steams Performance-Overlay (MangoHud, standardmäßig an),
  das auch erzeugte Bilder zählt; die eigenen Werte des Layers stehen unter F1 → Layer-Details. Die niedrigen
  Einstellungen gehen einen Schritt weiter (Objekte und Gras in der Ferne, Bloom, Tiefenunschärfe, Filmkorn und
  Lichtstrahlen, wo der Titel sie als Schalter hat), und die Mip-Verschiebung von v0.9.0-test.19 wird zurückgesetzt:
  Mit ihr zeigte ein Gesicht Rauschen, wo eine Texturstufe gelesen wurde, bevor sie gestreamt war. Der Messlauf misst
  die Teile beim Bauen frischer Deskriptor-Tabellen.
- v0.9.0-test.21 schärft das Bild auch mit Frame-Generierung: Der Compositor, der vorher schärfte, liegt dann nicht
  auf dem Weg zum Bildschirm, also geht F1 → Schärfe an die eigene Schärfung von FSR (im laufenden Spiel). Texturen
  im schrägen Winkel werden schärfer gefiltert (anisotrope Filterung 4, der Titel hatte 0), und kleine Objekte werden
  etwas früher weggelassen. Die Aufnahme-Threads geben freigegebene Ressourcen gesammelt ab statt einzeln unter einer
  gemeinsamen Sperre (Zehntausende pro Bild auf fünf Threads). FSR 3.1 skaliert schon das 1280×720 des Titels auf
  1920×1080 hoch (die Größe wählt der Titel; die RX 6600 XT hat kein FSR 4).
- v0.9.0-test.22 bringt eine niedrigste Stufe für die Spielgrafik und macht sie zum Standard: Objekte wechseln früher
  in ihre einfacheren Formen, weniger Gras, kleine Objekte fallen früher weg, Dekorationen in geringerer Auflösung.
  Die Messläufe hatten gezeigt, dass die Bildzeit pro 1.000 Zeichenbefehle um etwa 30 ms wächst, und die offene Welt
  hat 3.000 bis 6.000. F1 → Grafik → Spielgrafik: Maximal, Leistung (die Werte von v0.9.0-test.21) oder Spiel. Im
  normalen Spiel mit Frame-Generierung liefen v0.9.0-test.21 und test.22 im Schnitt mit 14,4 bis 14,5 gerenderten
  Bildern pro Sekunde (etwa 29 angezeigt), in ruhigeren Szenen mit 30 bis 38 angezeigten.
- v0.9.0-test.23 gibt den Kopien des Titelspeichers und dem, was von der Karte zurückkommt, mehr Threads (je 8): Die
  Sekunden unter 10 Bildern waren Szenenwechsel mit 46 ms Kopien pro Bild gegenüber 22 ms in den schnellen, während der
  Prozessor zu 61 bis 68 % ausgelastet war. Der Messlauf misst die Pässe der Karte nicht mehr, wodurch er ein Boot
  ganz zeichnete, das im normalen Spiel halb schwarz war.
- v0.9.0-test.24 nimmt die beiden Änderungen zurück, mit denen seit v0.9.0-test.18 und v0.9.0-test.19 die Bildfehler
  kamen (farbiges Rauschen auf Gesichtern, ein Boot im normalen Spiel halb schwarz und ohne Boden): Auffrischungen, die
  bekanntermaßen nichts kopieren, werden wieder erst nach der Abfrage des Schreibschutzes aussortiert, wie bis
  v0.9.0-test.17, und die Schadensmodelle des Titels bleiben, wie der Titel sie hat. Die anisotrope Filterung geht von
  4 auf 8. Spielgrafik Maximal geht noch eine Stufe tiefer (einfachere Formen der Objekte und Gras noch früher): Die
  Schießerei nach dem Boot hatte 6.000 bis 6.700 Zeichenbefehle pro Bild.
- v0.9.0-test.25 behält Texturen länger auf der Karte: Der Messlauf von v0.9.0-test.24 stand ab seiner zweiten Minute
  am Budget der Karte und gab 20,6 GB Texturen frei, von denen er 9,0 GB erneut anlegen und hochladen musste
  (Texturblöcke, die beim Fahren auf- und wieder abtauchten). Das Aufräumen beginnt bei 90 % des Budgets (vorher 88 %),
  geht bis 88 % (vorher 85 %) und nimmt über 95 % nur, was 3 s ungenutzt war (vorher 1,5 s). Ein Platz der eigenen
  Tabellen des Titels, den die Zeichenbefehle einer Liste erneut lesen, unverändert und ohne Änderung in der Liste seitdem,
  wird nicht noch einmal durchgegangen (30.000 pro Bild in der offenen Welt). Spielgrafik Maximal und Leistung legen die
  Rechenarbeit des Titels auf seine Grafik-Queue (weniger Übergaben, die die Schicht vorbereitet und abwartet; das halb
  schwarze Boot kam und ging mit dem Timing zwischen den Queues) und lassen den Titel 10 Texturstufen pro Bild laden
  (vorher 5, ausgelegt auf 30 Bilder pro Sekunde).
- v0.9.0-test.26 macht eigene Bilder zwischen denen des Titels (F1 und Launcher: Frame-Generierung 3x oder 4x; FSR 2x
  bleibt Standard): aus den letzten zwei Bildern, Blockvergleich je 16x16 Pixel und einem Bild entlang der Vektoren
  gemischt, gleichmäßig gezeigt von einem eigenen Thread, etwa ein Bild hinter dem Titel (nach der eingebauten
  Bildinterpolation von LakuenRecomp). Ein Grafikmenü stellt die Einstellungen des Titels einzeln ein (Sichtweite,
  Gras, Kleinteile, Texturstufen pro Bild, Bildschirm-Spiegelung, Wasserspiegelung, anisotrope Filterung; beim nächsten
  Start). Platzierte Views lassen die Wörter der Beschreibung weg, die der Titel nicht schreibt: Nach einer halben
  Stunde war ihre Tabelle voll und jede View blieb für den ganzen Lauf (Millionen Einträge, Gigabytes Speicher, sinkende
  Bildrate), aus VIctory-AMD und project-flamingo. Lautsprecher in der Welt (Telefonate, Fernseher) und Hall sind zu
  hören, das Raumlicht verwirft violetten Müll seiner Sonden, und Bildschirm-Spiegelungen und Lens Flares haben wieder
  die Qualität des Titels (gesprenkelte Böden, grüne Punkte im Regen).

Bekannte offene Probleme, an denen gearbeitet wird:

- Manche Gesichter (ein Baby) sind zeitweise schwarz; v0.9.0-test.13 macht Texturen erneut fällig, die hochgeladen
  wurden, bevor ihre Daten da waren. Augen von Figuren glänzten seltsam; v0.9.0-test.14 begrenzt Spiegelungen auf das
  Umgebungslicht.
- Bäume verschwinden in manchen Zwischensequenzen und tauchen wieder auf; zeitweise ist ein Artefakt im Bild.
- Die Beleuchtung von Räumen ist etwas grell, das Bild körnig.
- 30 Bilder pro Sekunde sind noch nicht erreicht. Nach den Uploads sind die nächsten Posten der Vorbereitung das
  Auffrischen der Kopien, die Deskriptor-Einträge, die der Titel in seinen Heap kopiert, und die Schreibüberwachung.

### Basis

Diese Linie baut auf **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** auf (über den
Fork [elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) von
darksidexc, einem Fork für die Radeon RX 6600 (8 GB, RDNA2): unter Windows mit einem i7-14700KF und 24 GB meldet er
etwa 10 fps auf der Karte im Series-S-Profil mit FidelityFX. Er baut auf avatarmanz/VIctory-7900XTX,
fxceless/victory-fork, DexNom, Belobug, myokex/victory-amd, cool_fox und
**[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** auf. Seine eigene README mit allen Danksagungen und
Messungen liegt unter [docs/dark/README-upstream.md](dark/README-upstream.md). Die gesamte Render-Arbeit gehört
ihren Autoren.

Für Proton übernommen: von **cool_fox** die Pipeline-Bibliothek unter Proton, die Rettung toter Pipeline-Worker, die
Schreibüberwachung in Stücken, Platzhalter für reservierten Speicher und die Reserve des Texturpools; von
**simon0302010** die eine Rücksprungkante pro Schleife im Übersetzer und den großen Stack für Pipeline-Worker; von
**[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** (Kyle Soderlund, nach fxceless/victory-fork#798)
der eigene Hochskalierer des Titels im Series-S-Profil, über Code-Patches, die gegen den bekannten Build geprüft werden,
und die Video-Ebenen, die bei jedem Nachsehen gehasht werden (das Intro-Video in Reihenfolge); von
**[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** 16-Bit-Werte über die Ansichten einer Tabelle,
wie sie sind (Münder, die sich bewegen, #927), und Texturen, die nach Lesezugriffen in ihre Seiten erneut fällig
werden (schwarze Gesichter).

### Was diese Linie ergänzt

**AppImage-Launcher**

- Ein Startfenster vor dem Spiel: Spielordner und ausführbare Datei des Titels (dort änderbar), ob der Shader-Cache
  aktuell ist, ein verfügbares Update mit einem Knopf, die Bild- und Leistungseinstellungen sowie **Spielen** oder
  **Messen** (ein Messlauf mit dem Diagnose-Build und dem Master-Log). Der Shader-Vorbau und der Download eines Updates
  zeigen ihren Fortschritt in einem Fenster im selben Look; dafür öffnet sich kein Terminalfenster mehr
  (`LEONUESEN_TERMINAL=1`: trotzdem eines; `LEONUESEN_NO_LAUNCHER=1`: Dialoge und Terminal wie bisher).
- Findet Proton in Steam, fragt einmal nach Spielordner und ausführbarer Datei des Titels und schreibt ein
  vollständiges Master-Log jedes Starts.
- Prüft beim Start die eigenen Releases dieses Repositorys und bietet das Update an: Download, SHA-256-Prüfung,
  Ersetzen, Neustart.
- Setzt die geprüften Einstellungen des Forks aus `scripts/play.ps1` (Series S, mit FidelityFX aus dem Unterordner
  `fidelityfx/` des Datenordners) sowie die Einstellungen, die diese Linie unter Proton gemessen hat, jede nur, wenn
  nicht schon gesetzt.
- Vorbau mit Fortschritt: Nach einem Update oder bei geänderten Spieldateien wird jedes Programm des Shader-Pakets in
  den Shader-Cache übersetzt (`victory shaders`); bei jedem Start werden die Host-Pipelines, mit denen frühere Läufe
  gezeichnet haben, gebaut, bevor der Titel startet (`victory warm`). Der Fortschritt erscheint als Balken im Terminal
  und als Fenster.
- Ein wineserver, der Speicheransichten in einem Baum hält (Wine-Bug 60868), in der CI aus dem Wine von Proton
  Experimental gebaut ([packaging/wineserver](../packaging/wineserver/README.md)). Der Launcher startet Proton über eine
  Kopie seines Ordners aus harten Links mit diesem wineserver, prüft einmal pro Proton-Version, ob beide
  zusammenpassen, und behält sonst Protons eigenen.
- `VICTORY_POOL_NO_ASSERT=1` (aus mangrove, nach WalliceCariasPerussio) verwandelt den Halt des Titels bei vollem Pool
  (7–8 Minuten in der Eröffnungsszene, VIctory #698) in die eigene Null-Rückgabe des Allokators.
- Ein eigener Mesa-Shader-Cache bis 16 GiB und Microsofts `d3dcompiler_47.dll` für die eigenen Hilfs-Shader der Schicht.
- Während der Titel läuft, schreibt das Log alle 5 s Auslastung, Takt, PCIe-Verbindung, Grafikspeicher und Leistung
  der Grafikkarte, die Auslastung des Prozessors, den wineserver und die fleißigsten Threads.

**F1-Menü**

Ein eigenes Fenster über dem laufenden Spiel, mit kdialog oder zenity als Rückfall: Anzeige (Fenster oder Vollbild),
Bildraten-Overlay, dunkle Bereiche, Konsolenprofil, woher die Grafikkarte den Speicher des Spiels liest, die
Hochskalierung (die des Spiels oder FidelityFX), wie zur Karte hochgeladen wird (Änderungen oder ganze Blöcke),
Frame-Generierung, ein Messlauf (startet einmal mit dem Diagnose-Build neu und schreibt die Zeit der Grafikkarte je
Art von Durchgang ins Log), dazu Zurück, Spiel neu starten und Beenden. Jede Einstellung sagt, wann sie wirkt; die Auswahl wird
in `~/.config/leonuesen/menu.conf` gespeichert.

**Behebungen in der Schicht für Proton**

- Pipeline-Worker, die unter Wine sterben, werden bemerkt, und ihre Pipelines werden auf einem Thread mit großem Stack
  neu gebaut; kein Bild wartet auf eine Pipeline, die lange braucht. Pipelines bleiben in einer Pipeline-Bibliothek,
  die vkd3d-proton annimmt.
- Der Übersetzer gibt jeder Schleife eine einzige Rücksprungkante: Sechs Compute-Programme, deren Übersetzung die
  Worker abstürzen ließ, werden jetzt gebaut.
- Pipelines, die der Treiber abgelehnt hat, werden je Übersetzer und Treiber notiert; der Vorbau überspringt sie und
  gibt einer Pipeline höchstens eine Minute.
- Der Speicher des Titels wird für die Grafikkarte kopiert, statt direkt über den PCIe-Bus gelesen zu werden, was ohne
  Resizable BAR die Karte etwa 950 ms pro Bild warten ließ. Standardmäßig liegen die Kopien ab 64 KiB auf der Karte.
- Die Kopie in den Backbuffer läuft in fester Reihenfolge mit dem Anzeigen, damit kein älteres Bild erscheint.
- Unter Wine lässt die Planung des Grafikspeichers 512 MB für Proton und den Desktop frei, und Texturen dürfen 97 %
  davon füllen; der für Render-Ziele frei gehaltene Platz schrumpft auf 256 MB, sobald sie 30 s nicht mehr gewachsen
  sind; kleine Karten halten ein Zehntel des Texturbudgets in Reserve.
- Dynamische Deskriptor-Plätze kommen zurück, wenn die Karte ihre Übergabe ausgeführt hat, nicht drei Bilder später
  mit der Host-Liste.
- Weniger von Wines Speichersperre: Die Schreibüberwachung arbeitet in Stücken von 8 MiB, und memcmp vergleicht
  16 Bytes pro Schritt (SSE2).
- Das Log zählt die Deskriptor-Plätze, die pro Zeichenbefehl gemacht werden, und die abgelehnten, sagt, warum
  Zeichenbefehle nicht liefen (noch keine Host-Pipeline, welche; Raytracing-Builder; nicht gebunden), und wie der
  Platz für Texturen gerechnet wird.
- Mehr Threads frischen die Kopien neben dem übergebenden Thread auf (die Hälfte der Threads des Prozessors weniger
  zwei, 4 bis 8).
- Ein Block im Speicher des Titels, der nach einem Schreibzugriff offen bleibt (weniger Schutzwechsel unter Wine), geht
  einmal ganz zur Karte und danach nur noch mit den geänderten Dwords, statt bei jedem Auffrischen ganz
  (`VICTORY_REST_DIFF`).
- Mit angeschlossenem Gamepad bleiben Tasten weg, die Steams Desktop-Layout für seine Knöpfe tippt (B als Esc): B
  öffnet nicht mehr zusätzlich das Pausenmenü; solange das Pad benutzt wird, drückt die Tastatur keine Knöpfe des
  Ersatz-Pads (die Pfeiltasten, die Steam für den Stick eines Steam Controllers tippt, öffneten das Handy).

### Benutzung

1. `Leonuesen-Dark-x86_64.AppImage` aus dem neuesten Release herunterladen und ausführbar machen.
2. Per Doppelklick oder aus einem Terminal starten: Das Startfenster öffnet sich.
3. Beim ersten Start dort den Spielordner wählen; nach Wunsch Bild- und Leistungseinstellungen setzen.
4. **Spielen** zum Spielen oder **Messen** für einen Messlauf drücken; ein Update erscheint dort mit eigenem Knopf.
5. Während des Spiels im Spielfenster **F1** drücken für das Einstellungsmenü.

Series-X-Profil statt Series S:

```sh
LEONUESEN_CONSOLE=series-x ./Leonuesen-Dark-x86_64.AppImage --run
```

Befehle: `--setup`, `--prebuild`, `--run`, `--capture` (Diagnose-Build: speichert Frames 1, 2, 4, 8 … als PNG),
`--diag` (Diagnose-Build: die Zeit der Grafikkarte je Art von Durchgang im Log), `--update`, `--report`, `--log`,
`--version`, `--help`.

### Einstellungen

| Einstellung | Wirkung |
| --- | --- |
| `LEONUESEN_CONSOLE=series-x\|series-s` | Konsolenprofil; Standard Series S, das geprüfte Profil des Forks, hochskaliert mit FidelityFX |
| `LEONUESEN_FULLSCREEN=1` | Randloses Vollbild; Standard ein Fenster von höchstens 1600×900, das Bild bleibt 1920×1080 |
| `VICTORY_FPS=1` | F1 → Layer-Details: die eigene Anzeige des Layers (mit Frame-Generierung nicht gezeichnet) mit Bildrate und Frametime, Last der Grafikkarte, Prozessor-Anteil (CPU) und Vorbereitungszeit des Layers pro Bild (PREP), belegtem Grafikspeicher gegen das Budget, das das System dem Spiel gibt (VRAM), und Arbeitsspeicher (RAM); auch in den Menüs als FPS-Anzeige, wirkt im laufenden Spiel |
| `LEONUESEN_HUD=0` | Ohne Steams Performance-Overlay (MangoHud, standardmäßig an, falls installiert; F1: FPS-Anzeige) |
| `LEONUESEN_FPS_LIMIT=<20\|24\|30>` | Bildratenbegrenzung über MangoHud (F1: Bildratenbegrenzung, ab v0.9.0-test.36; 0 oder leer: keine): gezeigte Bilder pro Sekunde, erzeugte mitgezählt, gleichmäßig verteilt; braucht MangoHuds Layer |
| `LEONUESEN_TITLE_FPS=60\|30\|game` | Die eigene Bildrate des Titels (desiredFPS, frameRateLimit in seiner settings.xml; ab xmem v0.1.2): standardmäßig 60, damit er über 30 gehen kann; 30 wie auf der Konsole; game lässt beides, wie der Titel es hat. Wirkt ab dem nächsten Start |
| `VICTORY_TARGETS_GROWTH_MB=<MB>` | Grafikspeicher, der für Render-Targets freigehalten wird, die nach dem Einschwingen einer Welt erneut wachsen (512; 0: der volle Platz wie bis v0.9.0-test.14) |
| `VICTORY_CARD_ROOM_FOR_TARGETS_MB=<MB>` | Grafikspeicher, der für die ersten Render-Targets einer Welt freigehalten wird (1.792 mit dem Series-S-Profil, sonst 3.072) |
| `LEONUESEN_GRAPHICS=maximal\|performance\|game` | Die eigenen Grafikeinstellungen des Titels auf den niedrigsten Werten (`maximal`, Standard), auf den niedrigen Werten des geprüften Series-S-Profils (`performance`) oder wie der Titel sie hatte (`game`); wirkt beim nächsten Start |
| `LEONUESEN_ASYNC_COMPUTE=1` | Mit `maximal` und `performance`: die Rechenarbeit des Titels auf einer eigenen Queue, wie der Titel sie hat (ab v0.9.0-test.25 auf seiner Grafik-Queue) |
| `VICTORY_TEXTURE_CHURN=1` | Texturen ab 88 % des Grafikspeicher-Budgets bis 85 % freigeben, über 95 % nach 1,5 s ohne Nutzung, wie bis v0.9.0-test.24 |
| `VICTORY_OWN_READY_ONCE=0` | Jeder Platz der eigenen Tabellen des Titels bei jedem Zeichenbefehl durchgegangen, wie bis v0.9.0-test.24 |
| `VICTORY_QUICK_GUARD=0` | Jeder Blick auf bewachten Spielspeicher nimmt die Sperre der Wächter für sich allein, auch wenn er nichts ändert, wie bis v0.9.0-test.31 |
| `LEONUESEN_SYSTEM_MESA=1` | Der Vulkan-Treiber des Systems, wie bis v0.9.0-test.38 (ab test.39 bringt das AppImage RADV aus Mesa 26.3.1 mit, packaging/mesa) |
| `VICTORY_AHEAD_SMALL=0` | Zusammengelegte Fragen einer Übergabe an die Schreibüberwachung dürfen bis 1 GB umfassen, wie bis v0.9.0-test.37 (ab test.38 enden sie bei 8 MB: Läufe, die nicht überwachten Speicher erreichten, wurden ganz abgelehnt; darksidexc 2a8d10b) |
| `VICTORY_STORE_BESIDE=0` / `VICTORY_OPEN_ONE_VIEW=1` | Series-S-Profil wie bis v0.9.0-test.37: Ein Schreibfehler öffnet seinen Block, und ein Schreibzugriff öffnet nur eine Ansicht seiner Seite (ab test.38 geht der Schreibzugriff am Wächter vorbei und öffnet alle Ansichten; darksidexc 79defa6) |
| `VICTORY_GUARD_OUTSIDE=0` | Ein Auffrischen schützt die genommenen Blöcke unter der Wächter-Sperre, wie bis v0.9.0-test.36 (ab test.37 ohne die Sperre, nachdem die Lücke gefunden war, die damit einen Schreibzugriff verlor: ein zwischendurch geöffneter Block galt als sauber) |
| `VICTORY_GUARD_BATCH=1` | Eine Übergabe bewacht den Speicher, den ihre Auffrischungen genommen haben, in einem Durchgang (FoxHound PR #80; nur in v0.9.0-test.35 an, ab test.36 nach einem Lauf, der hing, wieder aus; jedes Auffrischen bewacht seinen Bereich selbst) |
| `VICTORY_ASK_FIRST=0` | Eine Übergabe fragt die Schreibüberwachung erst, nachdem ihre ersten Schritte an die Karte gegangen sind, wie bis v0.9.0-test.35 (ab test.36 beginnt das Fragen auf einem eigenen Thread daneben, FoxHound 1af17ab, VIctory-NVIDIA edbf86e8) |
| `VICTORY_STALL_REPORT=0` | Keine Hänger-Meldung (ab v0.9.0-test.36: Kommt 8 s lang kein Bild, und nochmals nach 20 s, listet das Log die noch offene Arbeit der Schicht je Thread) |
| `VICTORY_FIRST_USE_KEEPS_EPOCH=1` | Die erste Nutzung einer Textur in einer Liste lässt das dort Bereitgemachte, wie es ist (nur in v0.9.0-test.32 an: Flackern und schwarze Texturen in der offenen Welt) |
| `VICTORY_REST_FRAMES=1` | Die Ruhe bewachter Blöcke, die der Titel immer wieder beschreibt, richtet sich nach seinen Bildern (nur in v0.9.0-test.33 an: viermal so viel kopiert pro Bild) |
| `LEONUESEN_OWN_WITH_FSR=1` | Mit eigenen Zwischenbildern (2x bis 4x) gestartet, wird auch der FidelityFX-Swapchain eingerichtet, zum Wechsel zu FSR im laufenden Spiel, wie von v0.9.0-test.27 bis test.33 (der Titel skaliert dann mit FidelityFX hoch) |
| `VICTORY_INTERP_TRUST=<x>` | Eigene Zwischenbilder: bis zu welchem mittleren Helligkeitsunterschied der Vektor eines Blocks genommen wird (0,08 nur in v0.9.0-test.33, Artefakte um die Figur); darüber das nähere echte Bild (0, Standard: jeder Vektor) |
| `VICTORY_INTERP_UI=0` | Mit den eigenen Zwischenbildern geht die Anzeigen-Ebene (HUD, Minimap) an den FidelityFX-Swapchain und flackert mit jedem eigenen Bild, wie in v0.9.0-test.29 und test.31 |
| `LEONUESEN_FRAMEGEN=0` | Ohne FidelityFX-Frame-Generierung (seit v0.9.0-test.20 standardmäßig an, wenn die FidelityFX-Dateien da sind; nimmt FidelityFX als Hochskalierer) |
| `LEONUESEN_FRAMEGEN=3\|4`, `VICTORY_INTERP=<2..4>`, `VICTORY_INTERP_RADIUS=<n>` | Eigene Zwischenbilder der Schicht: 3 oder 4 gezeigte Bilder je Bild des Titels (ab v0.9.0-test.26), gesucht innerhalb von n Texeln in Viertelgröße (12: 48 Pixel) |
| `LEONUESEN_CUSTOM=1` mit `LEONUESEN_LOD`, `LEONUESEN_GRASS`, `LEONUESEN_CULL`, `LEONUESEN_TEXSPEED`, `LEONUESEN_SSRO`, `LEONUESEN_WATER=low\|high`, `LEONUESEN_ANISO` | Die Einstellungen des Titels einzeln über der Spielgrafik-Stufe (lodScale, grassLod, smallCullThreshold, maxTexUpgradesPerFrame, ssroSampleCount, Wasserspiegelung, anisotropicFiltering; F1: Eigene Werte) |
| `VICTORY_OWNERLESS_VIEWS=<n>` | Höchstens so viele Tabelleneinträge platzierter Views (1.048.576; 0: alle, wie bis v0.9.0-test.25) |
| `LEONUESEN_UPSCALER=game\|fsr` | Der eigene Hochskalierer des Titels im Series-S-Profil (`game`, Standard: weniger Spielspeicher kopiert und zurückkopiert) oder FidelityFX (`fsr`, wie bisher) |
| `VICTORY_SHARPEN=<0..1>`, `VICTORY_AMBIENT_REFLECT=<Anteil>` | Nachschärfen des Bildes (0,5; 0: aus) und wie viel vom Umgebungslicht Spiegelungen höchstens haben (0,5; 0: wie das Spiel); beides auch in den Menüs, wirkt im laufenden Spiel |
| `LEONUESEN_UPLOAD=diff\|whole` | Blöcke, die der Titel beschrieben hat, gehen mit dem Geänderten hoch (`diff`, Standard seit v0.9.0-test.13) oder ganz bei jedem Auffrischen, solange sie offen bleiben (`whole`, wie bis v0.9.0-test.12, falls Licht oder Geometrie spinnen) |
| `LEONUESEN_FIDELITYFX=<Ordner>` | Ordner mit dem PC-FidelityFX-Loader; Standard der Unterordner `fidelityfx/` des Datenordners |
| `LEONUESEN_BUFFERS=card\|copies\|ps1` | Woher die Grafikkarte den Speicher des Titels liest: Kopien, die mit jeder Übergabe gemacht werden, die ab 64 KiB auf der Karte (`card`, Standard); dieselben Kopien alle im Arbeitsspeicher des PCs (`copies`); oder direkt wie in `play.ps1` (`ps1`), was die Karte auf den PCIe-Bus warten lässt |
| `LEONUESEN_ASYNC_PRESENT=1` | Die Kopie in den Backbuffer als eigener Flight wie in `play.ps1` (standardmäßig aus: das Intro-Video sprang damit vor und zurück) |
| `VICTORY_CARD_MARGIN_MB=<MB>` | Grafikspeicher, der für Proton und den Desktop frei bleibt (Standard 512) |
| `VICTORY_AMBIENT_FOLLOW=<Anteil>` | Wie schnell die Ersatz-Lichtschätzung dem Bild folgt, pro Frame (Standard 0,3; 1: sofort) |
| `VICTORY_PAD_ECHO=0` | Jede Taste zählt, auch die, die Steam für die Knöpfe eines Gamepads tippt |
| `LEONUESEN_WARM_ALL=1` | Baut vor dem Start jede Pipeline, die der Titel angelegt hat, nicht nur die, mit denen er gezeichnet hat (dauert viel länger) |
| `LEONUESEN_PROTON=<Pfad>` | Ein Proton-Skript oder Wine-Programm statt des in Steam gefundenen |
| `LEONUESEN_STOCK_WINESERVER=1` | Protons eigener wineserver statt des mitgelieferten |
| `LEONUESEN_POOL_ASSERT=1` | Behält den Pool-Halt des Titels |
| `LEONUESEN_NO_UPDATE=1` | Keine Update-Prüfung beim Start |
| `LEONUESEN_NO_LAUNCHER=1`, `LEONUESEN_TERMINAL=1` | Kein Startfenster (Dialoge und Terminal wie bisher); ein Terminalfenster neben dem Startfenster |
| `LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1` | Mehr Ausgaben im Log; Protons eigenes Log |
| `VICTORY_*` | Werden durchgereicht und gehen den Vorgaben vor |

Logs: `~/.local/share/leonuesen/logs`. Caches: `~/.local/share/leonuesen/cache-dark`.

### Lizenz

GPL-3.0, wie VIctory und die Forks, auf denen es aufbaut (siehe [LICENSE](../LICENSE)). Der mitgelieferte wineserver ist
aus Wine (LGPL-2.1-or-later) plus der in [packaging/wineserver](../packaging/wineserver/README.md) beschriebenen
Baum-Änderung gebaut.
