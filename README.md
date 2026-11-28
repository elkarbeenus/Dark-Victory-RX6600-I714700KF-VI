# Leonuesen Dark

**English** · [Deutsch](#deutsch)

## English

Leonuesen Dark runs an Xbox Series title from your own, legally obtained files on Linux and SteamOS through Proton,
packed as a single AppImage. No game files are included.

### Base

This line builds on **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** (through the fork
[elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) by
darksidexc, a fork tuned for the Radeon RX 6600 (8 GB, RDNA2): on Windows with an i7-14700KF and 24 GB it reports about
10 fps in the map on the Series S profile with FidelityFX. It builds on avatarmanz/VIctory-7900XTX, fxceless/victory-fork,
DexNom, Belobug, myokex/victory-amd, cool_fox and **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**. Its own
README, with every credit and its measurements, is kept in
[docs/dark/README-upstream.md](docs/dark/README-upstream.md). All rendering work belongs to its authors.

### What this repository adds

- **AppImage launcher** for Linux/SteamOS: finds Proton in Steam, asks once for the game folder and the title's
  executable, writes a complete master log of every start, and sets the fork's validated settings from `scripts/play.ps1`
  (Series S by default, with FidelityFX from the data folder's `fidelityfx/`), plus two Proton settings measured by
  cool_fox, each only if not set.
- **Prebuild with progress:** after an update or when the game files changed, every program of the shader pack is
  translated into the shader cache (`victory shaders`); at every start, the host pipelines earlier runs wrote down
  are made before the title starts (`victory warm`, with `VICTORY_PIPELINE_BOOK=1` set for the runs). Progress is
  drawn as a bar in the terminal and a window (zenity or kdialog), through `VICTORY_PROGRESS_FILE`.
- **A wineserver that keeps memory views in a tree** (Wine bug 60868), built in CI from the Wine of Proton
  Experimental ([packaging/wineserver](packaging/wineserver/README.md)); the launcher runs Proton through a copy of
  its folder made of hard links with that wineserver, checks once per Proton version that the two fit, and otherwise
  keeps Proton's own.
- **The pool stop:** `VICTORY_POOL_NO_ASSERT=1` (from mangrove, after WalliceCariasPerussio) turns the title's stop on
  a full pool (7-8 minutes into the opening scene, VIctory #698) into the allocator's own null return.
- A Mesa shader cache of its own, up to 16 GiB (the title writes down tens of thousands of pipelines; Mesa keeps
  1 GiB unless told otherwise), Microsoft's `d3dcompiler_47.dll` for the layer's own helper shaders, and notes in
  the master log on RAM plus swap and on thread priorities under Wine.

### Status

Test builds. Main test system: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB), 32 GB RAM, SteamOS, Proton Experimental.

### Use

1. Download `Leonuesen-Dark-x86_64.AppImage` from the latest release and make it executable.
2. Start it with a double-click (Series S profile) or from a terminal.
3. On the first start, choose the game folder and the title's executable.

Series X profile instead:

```sh
LEONUESEN_CONSOLE=series-x ./Leonuesen-Dark-x86_64.AppImage --run
```

The title runs in a window of at most 1600×900 (the picture stays 1920×1080); `LEONUESEN_FULLSCREEN=1` makes it
borderless fullscreen. `LEONUESEN_HUD=1` shows MangoHud's frame-rate overlay if it is installed. Ray tracing is off.

**F1** in the game's window opens the settings menu over the running game (kdialog or zenity): display, frame-rate
overlay, dark areas, console profile, frame generation, restart and quit. Each setting says when it takes effect;
"restart the game" ends the game and starts it again with them. The choices are kept in
`~/.config/leonuesen/menu.conf`.

Commands: `--setup`, `--prebuild`, `--run`, `--capture` (diagnostics build: saves frames 1, 2, 4, 8 … as PNG),
`--diag` (diagnostics build: the graphics card's time per kind of pass in the log), `--update`, `--report`, `--log`,
`--version`, `--help`.

Settings: `LEONUESEN_FULLSCREEN=1`, `LEONUESEN_HUD=1`, `LEONUESEN_WARM_ALL=1` (builds every pipeline the title created
before the start, not only those it drew with; takes much longer), `LEONUESEN_BUFFERS=card|copies|ps1` (where the graphics
card reads the title's memory: copies made with each submission, those from 64 KiB on the card, the default; the same
copies all in the PC's memory; or play.ps1's memory in place, which with late submissions can show a later frame's
bytes and makes the card wait on the PCIe bus), `LEONUESEN_ASYNC_PRESENT=1` (play.ps1's copy to the back buffer as a
flight of its own; off by default because the intro video stepped back and forth with it),
`VICTORY_CARD_MARGIN_MB=<MB>` (how much of the card's memory stays free for Proton and the desktop, default 512),
`LEONUESEN_CONSOLE=series-x|series-s`,
`LEONUESEN_FIDELITYFX=<folder>`, `LEONUESEN_FRAMEGEN=1`,
`LEONUESEN_PROTON=<path>`, `LEONUESEN_STOCK_WINESERVER=1`
(Proton's own wineserver), `LEONUESEN_POOL_ASSERT=1` (keeps the title's pool stop), `LEONUESEN_NO_UPDATE=1`,
`LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1`; `VICTORY_*` variables pass through and win over the defaults.

Logs: `~/.local/share/leonuesen/logs` (with the graphics card's load, clocks, PCIe link and memory, the processor's
load and the busiest threads every 5 s while the title runs). Caches: `~/.local/share/leonuesen/cache-dark`.

### License

GPL-3.0, as VIctory and the forks it builds on (see [LICENSE](LICENSE)). The bundled wineserver is built from Wine
(LGPL-2.1-or-later) plus the view-tree change described in [packaging/wineserver](packaging/wineserver/README.md).

---

## Deutsch

Leonuesen Dark startet einen Xbox-Series-Titel aus deinen eigenen, legal erworbenen Dateien unter Linux und SteamOS
über Proton, verpackt als ein einziges AppImage. Spieldateien sind nicht enthalten.

### Basis

Diese Linie baut auf **[Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI)** auf (über den
Fork [elkarbeenus/Dark-Victory-RX6600-I714700KF-VI](https://github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI)) von
darksidexc, einem Fork für die Radeon RX 6600 (8 GB, RDNA2): unter Windows mit einem i7-14700KF und 24 GB meldet er
etwa 10 fps auf der Karte im Series-S-Profil mit FidelityFX. Er baut auf avatarmanz/VIctory-7900XTX,
fxceless/victory-fork, DexNom, Belobug, myokex/victory-amd, cool_fox und
**[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** auf. Seine eigene README mit allen Danksagungen und
Messungen liegt unter [docs/dark/README-upstream.md](docs/dark/README-upstream.md). Die gesamte Render-Arbeit gehört
ihren Autoren.

### Was dieses Repository ergänzt

- **AppImage-Launcher** für Linux/SteamOS: findet Proton in Steam, fragt einmal nach Spielordner und ausführbarer
  Datei des Titels, schreibt ein vollständiges Master-Log jedes Starts und setzt die geprüften Einstellungen des Forks aus
  `scripts/play.ps1` (standardmäßig Series S, mit FidelityFX aus dem Unterordner `fidelityfx/` des Datenordners) sowie
  zwei von cool_fox unter Proton gemessene Einstellungen, jede nur, wenn nicht schon gesetzt.
- **Vorbau mit Fortschritt:** Nach einem Update oder bei geänderten Spieldateien wird jedes Programm des
  Shader-Pakets in den Shader-Cache übersetzt (`victory shaders`); bei jedem Start werden die Host-Pipelines gebaut,
  die frühere Läufe notiert haben, bevor der Titel startet (`victory warm`, mit `VICTORY_PIPELINE_BOOK=1` für die
  Läufe). Der Fortschritt erscheint als Balken im Terminal und als Fenster (zenity oder kdialog), über
  `VICTORY_PROGRESS_FILE`.
- **Ein wineserver, der Speicheransichten in einem Baum hält** (Wine-Bug 60868), in der CI aus dem Wine von Proton
  Experimental gebaut ([packaging/wineserver](packaging/wineserver/README.md)); der Launcher startet Proton über eine
  Kopie seines Ordners aus harten Links mit diesem wineserver, prüft einmal pro Proton-Version, ob beide
  zusammenpassen, und behält sonst Protons eigenen.
- **Der Pool-Halt:** `VICTORY_POOL_NO_ASSERT=1` (aus mangrove, nach WalliceCariasPerussio) verwandelt den Halt des
  Titels bei vollem Pool (7-8 Minuten in der Eröffnungsszene, VIctory #698) in die eigene Null-Rückgabe des
  Allokators.
- Ein eigener Mesa-Shader-Cache bis 16 GiB (der Titel notiert zehntausende Pipelines; Mesa behält sonst 1 GiB),
  Microsofts `d3dcompiler_47.dll` für die eigenen Hilfs-Shader der Schicht und Hinweise im Master-Log zu RAM plus Swap
  und zu Thread-Prioritäten unter Wine.

### Stand

Testbuilds. Haupt-Testsystem: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB), 32 GB RAM, SteamOS, Proton Experimental.

### Benutzung

1. `Leonuesen-Dark-x86_64.AppImage` aus dem neuesten Release herunterladen und ausführbar machen.
2. Per Doppelklick (Series-S-Profil) oder aus einem Terminal starten.
3. Beim ersten Start Spielordner und ausführbare Datei des Titels wählen.

Stattdessen das Series-X-Profil:

```sh
LEONUESEN_CONSOLE=series-x ./Leonuesen-Dark-x86_64.AppImage --run
```

Der Titel läuft in einem Fenster von höchstens 1600×900 (das Bild bleibt 1920×1080); `LEONUESEN_FULLSCREEN=1` macht
daraus randloses Vollbild. `LEONUESEN_HUD=1` zeigt das Bildraten-Overlay von MangoHud, falls es installiert ist.
Raytracing ist aus.

**F1** im Spielfenster öffnet das Einstellungsmenü über dem laufenden Spiel (kdialog oder zenity): Anzeige,
Bildraten-Overlay, dunkle Bereiche, Konsolenprofil, Frame-Generierung, Neustart und Beenden. Jede Einstellung sagt,
wann sie wirkt; „Spiel neu starten“ beendet das Spiel und startet es mit ihnen neu. Die Auswahl wird in
`~/.config/leonuesen/menu.conf` gespeichert.

Befehle: `--setup`, `--prebuild`, `--run`, `--capture` (Diagnose-Build: speichert Frames 1, 2, 4, 8 … als PNG),
`--diag` (Diagnose-Build: die Zeit der Grafikkarte je Art von Durchgang im Log), `--update`, `--report`, `--log`,
`--version`, `--help`.

Einstellungen: `LEONUESEN_FULLSCREEN=1`, `LEONUESEN_HUD=1`, `LEONUESEN_WARM_ALL=1` (baut vor dem Start jede Pipeline, die
der Titel angelegt hat, nicht nur die, mit denen er gezeichnet hat; dauert viel länger), `LEONUESEN_BUFFERS=card|copies|ps1`
(woher die Grafikkarte den Speicher des Titels liest: Kopien, die mit jeder Übergabe gemacht werden, die ab 64 KiB auf
der Grafikkarte, Standard; dieselben Kopien alle im Arbeitsspeicher des PCs; oder wie play.ps1 direkt, was mit späten
Übergaben Bytes eines späteren Bildes zeigen kann und die Grafikkarte auf den PCIe-Bus warten lässt),
`LEONUESEN_ASYNC_PRESENT=1` (die Kopie in den Backbuffer wie bei play.ps1 als eigener Flight; standardmäßig aus, weil
das Intro-Video damit vor und zurück sprang), `VICTORY_CARD_MARGIN_MB=<MB>` (wie viel Speicher der Grafikkarte für
Proton und den Desktop frei bleibt, Standard 512),
`LEONUESEN_CONSOLE=series-x|series-s`, `LEONUESEN_FIDELITYFX=<Ordner>`, `LEONUESEN_FRAMEGEN=1`,
`LEONUESEN_PROTON=<Pfad>`, `LEONUESEN_STOCK_WINESERVER=1`
(Protons eigener wineserver), `LEONUESEN_POOL_ASSERT=1` (behält den Pool-Halt des Titels), `LEONUESEN_NO_UPDATE=1`,
`LEONUESEN_DEBUG=1`, `LEONUESEN_PROTON_LOG=1`; `VICTORY_*`-Variablen werden durchgereicht und gehen den Vorgaben vor.

Logs: `~/.local/share/leonuesen/logs` (während der Titel läuft, alle 5 s mit Auslastung, Takt, PCIe-Verbindung und
Speicher der Grafikkarte, der Auslastung des Prozessors und den fleißigsten Threads). Caches: `~/.local/share/leonuesen/cache-dark`.

### Lizenz

GPL-3.0, wie VIctory und die Forks, auf denen es aufbaut (siehe [LICENSE](LICENSE)). Der mitgelieferte wineserver
ist aus Wine (LGPL-2.1-or-later) plus
der in [packaging/wineserver](packaging/wineserver/README.md) beschriebenen Baum-Änderung gebaut.
