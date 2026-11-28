# Leonuesen Dark

**English** · [Deutsch](#deutsch)

## English

Leonuesen Dark runs an Xbox Series title from your own, legally obtained files on Linux and SteamOS through Proton,
packed as a single AppImage. No game files are included.

### Status

Test builds (current: v0.9.0-test.9). Test system: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR off),
32 GB RAM plus 32 GiB swap, SteamOS, Proton Experimental.

Measured on that system at 1920×1080, ray tracing off:

- The title starts, loads quickly and reaches gameplay; sound plays without faults.
- v0.9.0-test.8: 11 to 15 frames a second in play, about 10 in cutscenes (v0.9.0-test.7: 8 to 11; v0.9.0-test.5:
  under 1).
- The graphics card no longer waits for the PC's memory; the processor's preparation of each frame (55 to 70 ms in
  steady scenes) is what limits it now.

Known open problems, being worked on:

- Shadows and lighting flicker at times: in busy places up to 5,232 draws a frame found no free descriptor slots and
  did not run. v0.9.0-test.9 gives the slots back as soon as the card has run their submission.
- Some faces look pixelated and some textures appear late: the card's memory kept room for render targets that never
  came. v0.9.0-test.9 gives most of it back once the targets have stopped growing.
- Characters' mouths do not move in cutscenes; v0.9.0-test.9 logs which draws run without a host pipeline.
- The intro video stepped forward and back (fixed in v0.9.0-test.8, not yet confirmed).
- Switches for motion blur and bloom in the F1 menu are planned.

### Base

This line builds on **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** (through the fork
[elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) by
darksidexc, a fork tuned for the Radeon RX 6600 (8 GB, RDNA2): on Windows with an i7-14700KF and 24 GB it reports about
10 fps in the map on the Series S profile with FidelityFX. It builds on avatarmanz/VIctory-7900XTX, fxceless/victory-fork,
DexNom, Belobug, myokex/victory-amd, cool_fox and **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**. Its own
README, with every credit and its measurements, is kept in
[docs/dark/README-upstream.md](docs/dark/README-upstream.md). All rendering work belongs to its authors.

Taken over for Proton: from **cool_fox** the pipeline library under Proton, the rescue of dead pipeline workers, the
write watch in pieces, placeholders for reserved memory and the texture pool's reserve; from **simon0302010** the
translator's single back edge per loop and the large stack for pipeline workers.

### What this line adds

**AppImage launcher**

- Finds Proton in Steam, asks once for the game folder and the title's executable, and writes a complete master log
  of every start.
- Checks this repository's own releases at start and offers the update: download, SHA-256 check, replace, restart.
- Sets the fork's validated settings from `scripts/play.ps1` (Series S, with FidelityFX from the data folder's
  `fidelityfx/`) plus the settings this line measured under Proton, each only if not already set.
- Prebuild with progress: after an update or when the game files changed, every program of the shader pack is
  translated into the shader cache (`victory shaders`); at every start the host pipelines that earlier runs drew with
  are made before the title starts (`victory warm`). Progress shows as a bar in the terminal and a window.
- A wineserver that keeps memory views in a tree (Wine bug 60868), built in CI from the Wine of Proton Experimental
  ([packaging/wineserver](packaging/wineserver/README.md)). The launcher runs Proton through a copy of its folder made
  of hard links with that wineserver, checks once per Proton version that the two fit, and otherwise keeps Proton's own.
- `VICTORY_POOL_NO_ASSERT=1` (from mangrove, after WalliceCariasPerussio) turns the title's stop on a full pool
  (7–8 minutes into the opening scene, VIctory #698) into the allocator's own null return.
- A Mesa shader cache of its own up to 16 GiB and Microsoft's `d3dcompiler_47.dll` for the layer's own helper shaders.
- Every 5 s while the title runs, the log records the graphics card's load, clocks, PCIe link, video memory and power,
  the processor's load, the wineserver and the busiest threads.

**F1 menu**

A window of its own over the running game, with kdialog or zenity as a fallback: display (window or fullscreen),
frame-rate overlay, dark areas, console profile, where the graphics card reads the game's memory, frame generation,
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

### Use

1. Download `Leonuesen-Dark-x86_64.AppImage` from the latest release and make it executable.
2. Start it with a double-click or from a terminal.
3. On the first start, choose the game folder and the title's executable.
4. Press **F1** in the game's window for the settings menu.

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
| `LEONUESEN_HUD=1` | MangoHud's frame-rate overlay, if installed |
| `LEONUESEN_FRAMEGEN=1` | FidelityFX frame generation (off by default) |
| `LEONUESEN_FIDELITYFX=<folder>` | Folder with the PC FidelityFX loader; default the data folder's `fidelityfx/` |
| `LEONUESEN_BUFFERS=card\|copies\|ps1` | Where the graphics card reads the title's memory: copies made with each submission, those from 64 KiB on the card (`card`, default); the same copies all in the PC's memory (`copies`); or in place as in `play.ps1` (`ps1`), which makes the card wait on the PCIe bus |
| `LEONUESEN_ASYNC_PRESENT=1` | The copy into the back buffer as a flight of its own, as in `play.ps1` (off by default: the intro video stepped back and forth with it) |
| `VICTORY_CARD_MARGIN_MB=<MB>` | Video memory left free for Proton and the desktop (default 512) |
| `LEONUESEN_WARM_ALL=1` | Builds every pipeline the title created before the start, not only those it drew with (takes much longer) |
| `LEONUESEN_PROTON=<path>` | A Proton script or Wine binary to use instead of the one found in Steam |
| `LEONUESEN_STOCK_WINESERVER=1` | Proton's own wineserver instead of the bundled one |
| `LEONUESEN_POOL_ASSERT=1` | Keeps the title's pool stop |
| `LEONUESEN_NO_UPDATE=1` | No update check at start |
| `LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1` | More output in the log; Proton's own log |
| `VICTORY_*` | Passed through; wins over the defaults |

Logs: `~/.local/share/leonuesen/logs`. Caches: `~/.local/share/leonuesen/cache-dark`.

### License

GPL-3.0, as VIctory and the forks it builds on (see [LICENSE](LICENSE)). The bundled wineserver is built from Wine
(LGPL-2.1-or-later) plus the view-tree change described in [packaging/wineserver](packaging/wineserver/README.md).

---

## Deutsch

Leonuesen Dark startet einen Xbox-Series-Titel aus deinen eigenen, legal erworbenen Dateien unter Linux und SteamOS
über Proton, verpackt als ein einziges AppImage. Spieldateien sind nicht enthalten.

### Stand

Testbuilds (aktuell: v0.9.0-test.9). Testsystem: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR aus),
32 GB RAM plus 32 GiB Swap, SteamOS, Proton Experimental.

Gemessen auf diesem System bei 1920×1080, Raytracing aus:

- Der Titel startet, lädt schnell und erreicht das Gameplay; der Ton läuft fehlerfrei.
- v0.9.0-test.8: 11 bis 15 Bilder pro Sekunde im Spiel, etwa 10 in Zwischensequenzen (v0.9.0-test.7: 8 bis 11;
  v0.9.0-test.5: unter 1).
- Die Grafikkarte wartet nicht mehr auf den Arbeitsspeicher des PCs; jetzt begrenzt die Vorbereitung jedes Bildes
  durch den Prozessor (55 bis 70 ms in ruhigen Szenen).

Bekannte offene Probleme, an denen gearbeitet wird:

- Schatten und Beleuchtung flackern zeitweise: An belebten Stellen fanden bis zu 5.232 Zeichenbefehle pro Bild keine
  freien Deskriptor-Plätze und liefen nicht. v0.9.0-test.9 gibt die Plätze zurück, sobald die Karte ihre Übergabe
  ausgeführt hat.
- Manche Gesichter wirken verpixelt, und manche Texturen erscheinen spät: Im Grafikspeicher blieb Platz für
  Render-Ziele reserviert, die nie kamen. v0.9.0-test.9 gibt das meiste davon zurück, sobald die Ziele nicht mehr
  wachsen.
- Die Münder der Figuren bewegen sich in Zwischensequenzen nicht; v0.9.0-test.9 schreibt ins Log, welche
  Zeichenbefehle ohne Host-Pipeline laufen.
- Das Intro-Video sprang vor und zurück (behoben in v0.9.0-test.8, noch nicht bestätigt).
- Schalter für Bewegungsunschärfe und Bloom im F1-Menü sind geplant.

### Basis

Diese Linie baut auf **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** auf (über den
Fork [elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) von
darksidexc, einem Fork für die Radeon RX 6600 (8 GB, RDNA2): unter Windows mit einem i7-14700KF und 24 GB meldet er
etwa 10 fps auf der Karte im Series-S-Profil mit FidelityFX. Er baut auf avatarmanz/VIctory-7900XTX,
fxceless/victory-fork, DexNom, Belobug, myokex/victory-amd, cool_fox und
**[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** auf. Seine eigene README mit allen Danksagungen und
Messungen liegt unter [docs/dark/README-upstream.md](docs/dark/README-upstream.md). Die gesamte Render-Arbeit gehört
ihren Autoren.

Für Proton übernommen: von **cool_fox** die Pipeline-Bibliothek unter Proton, die Rettung toter Pipeline-Worker, die
Schreibüberwachung in Stücken, Platzhalter für reservierten Speicher und die Reserve des Texturpools; von
**simon0302010** die eine Rücksprungkante pro Schleife im Übersetzer und den großen Stack für Pipeline-Worker.

### Was diese Linie ergänzt

**AppImage-Launcher**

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
  Experimental gebaut ([packaging/wineserver](packaging/wineserver/README.md)). Der Launcher startet Proton über eine
  Kopie seines Ordners aus harten Links mit diesem wineserver, prüft einmal pro Proton-Version, ob beide
  zusammenpassen, und behält sonst Protons eigenen.
- `VICTORY_POOL_NO_ASSERT=1` (aus mangrove, nach WalliceCariasPerussio) verwandelt den Halt des Titels bei vollem Pool
  (7–8 Minuten in der Eröffnungsszene, VIctory #698) in die eigene Null-Rückgabe des Allokators.
- Ein eigener Mesa-Shader-Cache bis 16 GiB und Microsofts `d3dcompiler_47.dll` für die eigenen Hilfs-Shader der Schicht.
- Während der Titel läuft, schreibt das Log alle 5 s Auslastung, Takt, PCIe-Verbindung, Grafikspeicher und Leistung
  der Grafikkarte, die Auslastung des Prozessors, den wineserver und die fleißigsten Threads.

**F1-Menü**

Ein eigenes Fenster über dem laufenden Spiel, mit kdialog oder zenity als Rückfall: Anzeige (Fenster oder Vollbild),
Bildraten-Overlay, dunkle Bereiche, Konsolenprofil, woher die Grafikkarte den Speicher des Spiels liest,
Frame-Generierung, dazu Zurück, Spiel neu starten und Beenden. Jede Einstellung sagt, wann sie wirkt; die Auswahl wird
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

### Benutzung

1. `Leonuesen-Dark-x86_64.AppImage` aus dem neuesten Release herunterladen und ausführbar machen.
2. Per Doppelklick oder aus einem Terminal starten.
3. Beim ersten Start Spielordner und ausführbare Datei des Titels wählen.
4. Im Spielfenster **F1** drücken für das Einstellungsmenü.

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
| `LEONUESEN_HUD=1` | Bildraten-Overlay von MangoHud, falls installiert |
| `LEONUESEN_FRAMEGEN=1` | FidelityFX-Frame-Generierung (standardmäßig aus) |
| `LEONUESEN_FIDELITYFX=<Ordner>` | Ordner mit dem PC-FidelityFX-Loader; Standard der Unterordner `fidelityfx/` des Datenordners |
| `LEONUESEN_BUFFERS=card\|copies\|ps1` | Woher die Grafikkarte den Speicher des Titels liest: Kopien, die mit jeder Übergabe gemacht werden, die ab 64 KiB auf der Karte (`card`, Standard); dieselben Kopien alle im Arbeitsspeicher des PCs (`copies`); oder direkt wie in `play.ps1` (`ps1`), was die Karte auf den PCIe-Bus warten lässt |
| `LEONUESEN_ASYNC_PRESENT=1` | Die Kopie in den Backbuffer als eigener Flight wie in `play.ps1` (standardmäßig aus: das Intro-Video sprang damit vor und zurück) |
| `VICTORY_CARD_MARGIN_MB=<MB>` | Grafikspeicher, der für Proton und den Desktop frei bleibt (Standard 512) |
| `LEONUESEN_WARM_ALL=1` | Baut vor dem Start jede Pipeline, die der Titel angelegt hat, nicht nur die, mit denen er gezeichnet hat (dauert viel länger) |
| `LEONUESEN_PROTON=<Pfad>` | Ein Proton-Skript oder Wine-Programm statt des in Steam gefundenen |
| `LEONUESEN_STOCK_WINESERVER=1` | Protons eigener wineserver statt des mitgelieferten |
| `LEONUESEN_POOL_ASSERT=1` | Behält den Pool-Halt des Titels |
| `LEONUESEN_NO_UPDATE=1` | Keine Update-Prüfung beim Start |
| `LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1` | Mehr Ausgaben im Log; Protons eigenes Log |
| `VICTORY_*` | Werden durchgereicht und gehen den Vorgaben vor |

Logs: `~/.local/share/leonuesen/logs`. Caches: `~/.local/share/leonuesen/cache-dark`.

### Lizenz

GPL-3.0, wie VIctory und die Forks, auf denen es aufbaut (siehe [LICENSE](LICENSE)). Der mitgelieferte wineserver ist
aus Wine (LGPL-2.1-or-later) plus der in [packaging/wineserver](packaging/wineserver/README.md) beschriebenen
Baum-Änderung gebaut.
