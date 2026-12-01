# Leonuesen Dark

**English** · [Deutsch](#deutsch)

## English

Leonuesen Dark runs an Xbox Series title on Linux and SteamOS through Proton, packed as a single AppImage with a
launcher, an in-game settings menu (F1) and updates from inside the program. No game files are included.

### Current state (v0.9.0-test.39)

Test system: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR off), 32 GB RAM, SteamOS, Proton Experimental.
Series S profile, 1920×1080, ray tracing off, FSR frame generation 2x:

| Scene | Frames shown a second |
|---|---|
| Quiet cutscenes | 30 to 39 |
| Hectic cutscenes, walking | about 20 to 28 |
| Driving in the open world (7,000 to 10,000 draws a frame) | about 16 to 34 |
| Shootouts | still under 20 |

The processor is the limit, not the graphics card: each of the title's draws costs the layer processor time (its
descriptor tables above all), the card works about a quarter of the frame.

These are frames shown: with frame generation 2x every second one is generated. In the open world the title itself
makes about 9 to 11 frames a second (90 to 100 ms a frame, of it 30 to 40 ms copying the title's memory to the card
and about 20 ms copying it back), so 2x shows about 20; it looks smoother but answers no faster.

New in v0.9.0-test.39:

- **The AppImage carries its own Vulkan driver: RADV from Mesa 26.3.1** (SteamOS 3.9 has 26.2). On a CPU-bound Ryzen
  7 5800X a newer Mesa gave 30 % more frames (10.1 → 13.1 fps, measured by SlaktarnVI). Only the AppImage's game uses
  it; the system is not touched. `LEONUESEN_SYSTEM_MESA=1`: the system's driver. The first start compiles the
  pipelines again for the new driver.
- **The log tells of transparent huge pages**: with `always` the kernel walks the title's memory some 8 times quicker
  at every submission (+10 % frames measured elsewhere). It is a setting for the whole machine, so the launcher only
  names the command.

New in v0.9.0-test.38 (three measures from darksidexc, measured there on an RX 6600, each switchable):

- **Capped write-watch askings** (`VICTORY_AHEAD_SMALL=0`: as before): a submission asks the kernel about the memory
  its refreshes read in merged runs. A run grown over the whole neighbourhood reached memory the kernel does not watch
  and was refused whole, then asked again by halves. Runs now stop at 8 MB. Measured there: median frame 69 → 62 ms,
  p90 91 → 74 ms.
- **The title's faulting stores go beside the guard** (Series S profile, `VICTORY_STORE_BESIDE=0`: as before): the
  store is done through our own view of the page and the block stays read-only, instead of opening it. Measured there:
  about 72 % fewer pages written, median frame about 3 % better.
- **A write opens every view of its page again** (Series S profile, `VICTORY_OPEN_ONE_VIEW=1`: one view, as before):
  opening only the one view cost 19 to 22 % more per draw there, from faults again.
- The Debug run switches `VICTORY_GUARD_OUTSIDE`, `VICTORY_STORE_BESIDE` and `VICTORY_AHEAD_SMALL` (eight phases of 30
  seconds).

New in v0.9.0-test.37:

- **The guards change protections with their lock let go** (`VICTORY_GUARD_OUTSIDE=0`: under the lock, as before):
  making the memory a refresh took read-only is a call into Wine's memory manager, and every write fault of the
  title's, every write of ours and every other refresh waited for the guards' lock meanwhile, 145 to 183 ms a frame of
  all threads' time in a measuring run. The switch was there since test.34 but off, as two tests of the guards lost a
  write with it. A trace of the order of events found why: a block opened by a write while the lock was let go could
  be noted unwritten and stay writable. That is fixed, and the guards' tests run with it on. The Debug run switches it
  on and off every 30 seconds, with `VICTORY_ASK_FIRST`; how many frames it brings is still to be measured.

New in v0.9.0-test.36:

- **test.35's guards in one go are off again** (`VICTORY_GUARD_BATCH=1`: on): one run hung after three minutes, one
  game thread busy and the card idle for 30 seconds, until the game's own watchdog ended it. That change works where
  threads wait for each other, so it is the first suspect; not proven. The Debug run still switches it on and off.
- **Stall report**: when no picture comes for 8 seconds, and again at 20, the log lists the layer's work still open
  on each thread, or that none is (`VICTORY_STALL_REPORT=0`: none). The next hang shows where it waits.
- **The write watch is asked beside the first steps** (ported from FoxHound 1af17ab, from VIctory-NVIDIA edbf86e8): a
  submission's asking which of the game's memory was written begins on a thread of its own while its first steps go
  to the card, instead of after them; what it did not cover is asked for afterwards (`VICTORY_ASK_FIRST=0`: as
  before). Also switched in the Debug run.
- **Frame limit** in the F1 menu (Leistung: Bildratenbegrenzung, off, 20, 24 or 30, after a restart): MangoHud holds
  the pictures shown, generated ones counted, to even intervals (`LEONUESEN_FPS_LIMIT`). It evens out the pacing; it
  adds no frames.

New in v0.9.0-test.35:

- **A submission guards the memory it refreshes in one go** (ported from FoxHound PR #80, from VIctory-NVIDIA): each
  refresh guarded its own range in rounds of one shared lock, and the threads mostly waited for each other. There it
  took the guard work from 20 to 7 ms a frame with no stale copy found. A stress test with writes all the while checks
  that nothing is lost (`VICTORY_GUARD_BATCH=0`: as before). The Debug run switches it on and off every 30 seconds.

New in v0.9.0-test.34:

- **Own frame generation on the game's own upscaler**: started with 2x to 4x, our own frames no longer set up
  FidelityFX's swap chain, so that with **Hochskalierung: Spiel** the game keeps its own upscaler, which copies far
  less of its memory each frame (38 instead of 88 MB to the card, 0.8 instead of 21.6 MB back, as measured in
  VIctory-NVIDIA). The HUD and minimap are drawn by our frames over every frame shown. Switching between FSR and our
  own frames takes a restart (`LEONUESEN_OWN_WITH_FSR=1`: as before).
- test.33's rests by the frame time copied four times as much a frame and are off again (`VICTORY_REST_FRAMES=1`), as
  is the trust in motion vectors, which showed artefacts around the character (`VICTORY_INTERP_TRUST=<x>`).

New in v0.9.0-test.33:

- **Guarded memory the game writes every frame rests open across frames**: such a block was made read-only again
  within its frame and faulted again in the next (test.31's measuring run: 1,000 to 1,330 blocks made read-only, 474
  write faults and 1,068 pages copied whole again a frame, all under one lock). Its rest now goes by the game's frame
  time (at least four frames); what rests is compared at every refresh, so nothing is missed
  (`VICTORY_REST_FRAMES=0`: as before).
- **Back to test.31's picture**: test.32's held epoch (`VICTORY_FIRST_USE_KEEPS_EPOCH`) is off by default again; with it
  the open world showed flicker and black textures, and the frame rate was the same.
- **Own frame generation**: where the motion search finds no match (glittering highlights), the nearer real frame is
  shown instead of a wrongly moved one (`VICTORY_INTERP_TRUST=0`: as before).

New in v0.9.0-test.32, the first step of the larger rework (each part can be switched off on its own):

- **Fewer waits for the guards of the title's memory**: a look at guarded memory that changes nothing no longer takes
  the guards' lock for itself. The measuring run of test.31 waited 145 to 183 ms a frame on all threads for that lock,
  the game's recording threads 38 to 53 ms of it (`VICTORY_QUICK_GUARD=0`: as before).
- **Descriptor tables made ready once per list**: a texture's first use in a list no longer makes every table, slot
  and view already made ready in it be gone through again at the next draw (`VICTORY_FIRST_USE_KEEPS_EPOCH=0`: as
  before).
- **Own frame generation 2x to 4x without flicker**: the HUD, the minimap and what loading screens and videos show are
  drawn over every frame shown; FidelityFX's swap chain keeps the way to the screen it had in test.29
  (`VICTORY_INTERP_UI=0`: as before). FSR 2x is unchanged.
- A line every ten seconds in the log counts how often tables were found ready and how often guarded memory was only
  looked at.

New in v0.9.0-test.31: the state of test.29 again. Test.30 drew the overlay plane over our own frames in between,
which kept the HUD steady but cost frame rate. With our own 2x the minimap and icons still change from frame to frame;
FSR 2x is the recommended mode.

New in v0.9.0-test.29: the Debug run shows the descriptor table path in finer parts (the next step's measurement).

New in v0.9.0-test.28: the single graphics settings as steps like a PC game's menu (Minimal to Ultra), and the F1
menu scrolls when they are open.

New in v0.9.0-test.27: frame generation switches while the game runs (F1: Aus, FSR, 2x, 3x, 4x; it takes effect when
the menu closes; our own modes use FidelityFX's upscaling path as FSR does), motion blur is wholly off, the layer's own
figures no longer show over the Steam-style overlay, and the start window's measuring run is called **Debug**.

New in v0.9.0-test.26:

- **Own frame generation 2x to 4x** (F1: Frame-Generierung), beside FSR 2x: frames made from the last two pictures,
  shown evenly, about one frame behind. Fast motion shows faults at low frame rates.
- **Graphics menu with single settings** (F1: Eigene Werte): detail at a distance, grass, small objects, texture levels
  a frame, screen-space reflections, water reflections, anisotropic filtering (at the next start).
- Long sessions no longer slow down after half an hour (placed views kept for the whole run, gigabytes of memory).
- Phone calls, TVs and reverb are heard; the room light drops violet garbage; reflections and lens flares at the
  title's own quality (speckled floors, green dots in rain).
- From v0.9.0-test.25: textures stay on the card longer (blocks of texture popping in and out while driving), less
  work per draw, the title's compute work on its graphics queue.

### Known problems

- Under 30 frames a second in shootouts and fast driving (processor time per draw).
- Rooms are lit somewhat too brightly (ray tracing off, the light is estimated).
- An object behind a character shows an artifact in one cutscene.
- Population and traffic density cannot be set: the title has no such setting.

### Compared with other versions

| | Leonuesen Dark | [Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI) | [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) | [VIctory-AMD](https://github.com/BackseatDrivers-Unbound/VIctory-AMD) |
|---|---|---|---|---|
| System | Linux, SteamOS (Proton) | Windows | Windows | Windows |
| Package | One AppImage, launcher, updates inside | Program files | Program files | Program files |
| Made for | RX 6600 XT, 8 GB, without Resizable BAR | RX 6600, 8 GB | NVIDIA RTX | AMD |
| Frame generation | FSR 2x, own 3x and 4x | not stated | DLSS 2x to 6x | FSR 3 |
| Graphics settings | Steps and single sliders, F1 and launcher | Script | F1 menu | F1 menu |
| Overlay | Steam style (MangoHud) | not stated | F3 panel | not stated |
| Ray tracing | Off | not stated | On RTX cards | Research (RDNA 4) |

### Use

1. Download `Leonuesen-Dark-x86_64.AppImage` from the latest release and make it executable.
2. Start it: the start window opens. On the first start choose the game folder.
3. **Spielen** plays, **Debug** makes a measuring run; updates show there with their own button.
4. **F1** in the game's window opens the settings menu.

Main settings (also in the menus):

| Setting | Meaning |
|---|---|
| `LEONUESEN_FRAMEGEN=0\|1\|2\|3\|4` | Frame generation: off, FSR 2x (default), own 2x, 3x, 4x |
| `LEONUESEN_GRAPHICS=maximal\|performance\|game` | The title's graphics: lowest (default), low, as the title has them |
| `LEONUESEN_CUSTOM=1` | The single sliders over the step |
| `LEONUESEN_UPSCALER=fsr` | FidelityFX as the upscaler (sharper) |
| `LEONUESEN_HUD=0` | Without the Steam-style overlay |
| `LEONUESEN_CONSOLE=series-x` | Series X profile instead of Series S |

Every setting, the history of each test build and the measurements: [docs/HISTORY.md](docs/HISTORY.md).

### Base and license

Builds on [Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI) by darksidexc and the forks
before it, down to [Marvisak/VIctory](https://github.com/Marvisak/VIctory); single changes taken over from
cool_fox, VIctory-NVIDIA, VIctory-AMD, fxceless/victory-fork and others are credited in the source and in
[docs/HISTORY.md](docs/HISTORY.md). All rendering work belongs to its authors. GPL-3.0 (see [LICENSE](LICENSE)); the
bundled wineserver is built from Wine (LGPL-2.1-or-later), see [packaging/wineserver](packaging/wineserver/README.md).

---

## Deutsch

Leonuesen Dark startet einen Xbox-Series-Titel unter Linux und SteamOS über Proton, verpackt als ein einziges AppImage
mit Launcher, Einstellungsmenü im Spiel (F1) und Updates aus dem Programm heraus. Spieldateien sind nicht enthalten.

### Aktueller Stand (v0.9.0-test.39)

Testsystem: Ryzen 7 5800X3D, Radeon RX 6600 XT (8 GB, Resizable BAR aus), 32 GB RAM, SteamOS, Proton Experimental.
Series-S-Profil, 1920×1080, Raytracing aus, FSR-Frame-Generierung 2x:

| Szene | Angezeigte Bilder pro Sekunde |
|---|---|
| Ruhige Cutscenes | 30 bis 39 |
| Hektische Cutscenes, zu Fuß | etwa 20 bis 28 |
| Autofahrt in der offenen Welt (7.000 bis 10.000 Zeichenbefehle pro Bild) | etwa 16 bis 34 |
| Schießereien | noch unter 20 |

Die Grenze ist der Prozessor, nicht die Grafikkarte: Jeder Zeichenbefehl des Titels kostet die Schicht Prozessorzeit
(vor allem seine Deskriptortabellen), die Karte arbeitet etwa ein Viertel des Bildes.

Das sind gezeigte Bilder: Mit Frame-Generierung 2x ist jedes zweite erzeugt. In der offenen Welt macht der Titel selbst
etwa 9 bis 11 Bilder pro Sekunde (90 bis 100 ms pro Bild, davon 30 bis 40 ms Kopieren des Spielspeichers zur Karte und
etwa 20 ms Zurückkopieren), 2x zeigt also etwa 20. Das sieht flüssiger aus, reagiert aber nicht schneller.

Neu in v0.9.0-test.39:

- **Das AppImage bringt einen eigenen Vulkan-Treiber mit: RADV aus Mesa 26.3.1** (SteamOS 3.9 hat 26.2). Auf einem
  CPU-begrenzten Ryzen 7 5800X brachte ein neueres Mesa 30 % mehr Bilder (10,1 → 13,1 fps, gemessen bei SlaktarnVI).
  Nur das Spiel des AppImages nutzt ihn, das System bleibt unberührt. `LEONUESEN_SYSTEM_MESA=1`: der Treiber des
  Systems. Der erste Start baut die Pipelines für den neuen Treiber neu.
- **Das Log nennt den Zustand der Transparent Huge Pages**: Mit `always` geht der Kernel den Spielspeicher bei jeder
  Übergabe etwa achtmal schneller durch (anderswo +10 % Bilder gemessen). Die Einstellung gilt für den ganzen Rechner,
  deshalb nennt der Launcher nur den Befehl.

Neu in v0.9.0-test.38 (drei Maßnahmen aus darksidexc, dort auf einer RX 6600 gemessen, jede abschaltbar):

- **Begrenzte Fragen an die Schreibüberwachung** (`VICTORY_AHEAD_SMALL=0`: wie bisher): Eine Übergabe fragt den Kernel
  in zusammengelegten Läufen nach dem Speicher, den ihre Auffrischungen lesen. Ein über die ganze Umgebung gewachsener
  Lauf erreichte Speicher, den der Kernel nicht überwacht, wurde ganz abgelehnt und dann halbiert neu gefragt. Läufe
  enden jetzt bei 8 MB. Dort gemessen: Bildzeit im Median 69 → 62 ms, p90 91 → 74 ms.
- **Schreibzugriffe des Spiels gehen am Wächter vorbei** (Series-S-Profil, `VICTORY_STORE_BESIDE=0`: wie bisher): Der
  Schreibzugriff läuft über unsere eigene Ansicht der Seite, und der Block bleibt geschützt, statt geöffnet zu werden.
  Dort gemessen: etwa 72 % weniger beschriebene Seiten, Bildzeit im Median etwa 3 % besser.
- **Ein Schreibzugriff öffnet wieder alle Ansichten seiner Seite** (Series-S-Profil, `VICTORY_OPEN_ONE_VIEW=1`: nur
  eine, wie bisher): Nur eine zu öffnen kostete dort 19 bis 22 % mehr pro Zeichenbefehl durch erneute Schreibfehler.
- Der Debug-Lauf schaltet `VICTORY_GUARD_OUTSIDE`, `VICTORY_STORE_BESIDE` und `VICTORY_AHEAD_SMALL` (acht Phasen à 30
  Sekunden).

Neu in v0.9.0-test.37:

- **Die Wächter ändern den Speicherschutz ohne ihre Sperre** (`VICTORY_GUARD_OUTSIDE=0`: unter der Sperre, wie bisher):
  Den Speicher, den ein Auffrischen genommen hat, schreibgeschützt zu machen, ist ein Aufruf in Wines Speicherverwaltung,
  und währenddessen warteten jeder Schreibfehler des Spiels, jedes eigene Schreiben und jedes andere Auffrischen auf die
  Sperre der Wächter, in einem Messlauf 145 bis 183 ms pro Bild über alle Threads. Den Schalter gab es seit test.34, aber
  aus, weil zwei Wächter-Tests damit einen Schreibzugriff verloren. Ein Mitschnitt der Reihenfolge zeigte den Grund: Ein
  Block, den ein Schreibzugriff öffnete, während die Sperre los war, konnte als unbeschrieben gelten und beschreibbar
  bleiben. Das ist behoben, und die Wächter-Tests laufen damit. Der Debug-Lauf schaltet ihn alle 30 Sekunden an und aus,
  zusammen mit `VICTORY_ASK_FIRST`; wie viele Bilder er bringt, ist noch zu messen.

Neu in v0.9.0-test.36:

- **Die gebündelten Wächter aus test.35 sind wieder aus** (`VICTORY_GUARD_BATCH=1`: an): Ein Lauf hing nach drei
  Minuten, ein Spiel-Thread ausgelastet und die Karte 30 Sekunden untätig, bis der Wächter des Spiels ihn beendete.
  Diese Änderung arbeitet genau dort, wo Threads aufeinander warten, und ist deshalb der erste Verdacht; bewiesen ist
  es nicht. Der Debug-Lauf schaltet sie weiter an und aus.
- **Hänger-Meldung**: Kommt 8 Sekunden lang kein Bild, und nochmals nach 20, listet das Log die noch offene Arbeit der
  Schicht je Thread, oder dass keine offen ist (`VICTORY_STALL_REPORT=0`: keine). Der nächste Hänger zeigt so, wo er
  wartet.
- **Die Schreibüberwachung wird neben den ersten Schritten gefragt** (übertragen aus FoxHound 1af17ab, aus
  VIctory-NVIDIA edbf86e8): Die Frage einer Übergabe, welcher Spielspeicher beschrieben wurde, beginnt auf einem eigenen
  Thread, während ihre ersten Schritte an die Karte gehen, statt danach; was sie nicht abdeckt, wird danach gefragt
  (`VICTORY_ASK_FIRST=0`: wie bisher). Auch im Debug-Lauf geschaltet.
- **Bildratenbegrenzung** im F1-Menü (Leistung: Bildratenbegrenzung, aus, 20, 24 oder 30, nach Neustart): MangoHud hält
  die gezeigten Bilder, erzeugte mitgezählt, in gleichen Abständen (`LEONUESEN_FPS_LIMIT`). Das gleicht den Takt aus,
  bringt aber keine zusätzlichen Bilder.

Neu in v0.9.0-test.35:

- **Eine Übergabe bewacht den Speicher, den sie auffrischt, in einem Durchgang** (übertragen aus FoxHound PR #80, aus
  VIctory-NVIDIA): Jedes Auffrischen bewachte seinen Bereich in eigenen Runden einer gemeinsamen Sperre, und die
  Threads warteten meist aufeinander. Dort sank die Wächter-Arbeit von 20 auf 7 ms pro Bild, ohne veraltete Kopie. Ein
  Stresstest mit ständigen Schreibzugriffen prüft, dass nichts verloren geht (`VICTORY_GUARD_BATCH=0`: wie bisher).
  Der Debug-Lauf schaltet es alle 30 Sekunden an und aus.

Neu in v0.9.0-test.34:

- **Eigene Frame-Generierung mit dem Hochskalierer des Spiels**: Mit 2x bis 4x gestartet, richten die eigenen
  Zwischenbilder den FidelityFX-Swapchain nicht mehr ein. Mit **Hochskalierung: Spiel** behält das Spiel so seinen
  eigenen Hochskalierer, der pro Bild weit weniger Spielspeicher kopiert (38 statt 88 MB zur Karte, 0,8 statt 21,6 MB
  zurück, gemessen in VIctory-NVIDIA). HUD und Minimap zeichnen die eigenen Zwischenbilder über jedes gezeigte Bild.
  Zwischen FSR und eigenen Zwischenbildern wechselt man nach einem Neustart (`LEONUESEN_OWN_WITH_FSR=1`: wie bisher).
- Die Ruhezeiten nach der Bildzeit aus test.33 kopierten pro Bild viermal so viel und sind wieder aus
  (`VICTORY_REST_FRAMES=1`), ebenso das Vertrauen in Bewegungsvektoren, das Artefakte um die Figur zeigte
  (`VICTORY_INTERP_TRUST=<x>`).

Neu in v0.9.0-test.33:

- **Bewachter Speicher, den das Spiel jedes Bild beschreibt, bleibt über Bilder hinweg offen**: Ein solcher Block wurde
  noch im selben Bild wieder schreibgeschützt und löste im nächsten erneut einen Fehler aus (Messlauf von test.31: pro
  Bild 1.000 bis 1.330 Blöcke geschützt, 474 Schreibfehler und 1.068 Seiten ganz neu kopiert, alles unter einer
  Sperre). Seine Ruhezeit richtet sich jetzt nach der Bildzeit des Spiels (mindestens vier Bilder); was ruht, wird bei
  jedem Auffrischen verglichen, es geht nichts verloren (`VICTORY_REST_FRAMES=0`: wie bisher).
- **Zurück zum Bild von test.31**: Die festgehaltene Epoche aus test.32 (`VICTORY_FIRST_USE_KEEPS_EPOCH`) ist wieder
  standardmäßig aus; mit ihr zeigte die offene Welt Flackern und schwarze Texturen, bei gleicher Bildrate.
- **Eigene Frame-Generierung**: Wo die Bewegungssuche nichts Passendes findet (glitzernde Glanzlichter), wird das
  nähere echte Bild gezeigt statt eines falsch verschobenen (`VICTORY_INTERP_TRUST=0`: wie bisher).

Neu in v0.9.0-test.32, der erste Schritt des größeren Umbaus (jeder Teil einzeln abschaltbar):

- **Weniger Warten auf die Wächter des Spielspeichers**: Ein Blick auf bewachten Speicher, der nichts ändert, nimmt
  deren Sperre nicht mehr für sich allein. Der Messlauf von test.31 wartete pro Bild 145 bis 183 ms auf allen Threads
  auf diese Sperre, die Aufnahme-Threads des Spiels 38 bis 53 ms davon (`VICTORY_QUICK_GUARD=0`: wie bisher).
- **Deskriptortabellen einmal pro Liste bereit**: Die erste Nutzung einer Textur in einer Liste lässt nicht mehr jede
  dort schon bereitgemachte Tabelle, jeden Platz und jede View beim nächsten Zeichenbefehl erneut durchgehen
  (`VICTORY_FIRST_USE_KEEPS_EPOCH=0`: wie bisher).
- **Eigene Frame-Generierung 2x bis 4x ohne Flackern**: HUD, Minimap und was Ladebildschirme und Videos zeigen, werden
  über jedes gezeigte Bild gezeichnet; der FidelityFX-Swapchain behält den Weg zum Bildschirm von test.29
  (`VICTORY_INTERP_UI=0`: wie bisher). FSR 2x bleibt unverändert.
- Eine Zeile alle zehn Sekunden im Log zählt, wie oft Tabellen schon bereit waren und wie oft bewachter Speicher nur
  angesehen wurde.

Neu in v0.9.0-test.31: Wieder der Stand von test.29. Test.30 zeichnete die Anzeigen-Ebene über die eigenen
Zwischenbilder; das hielt das HUD ruhig, kostete aber Bildrate. Mit eigener 2x wechseln Minimap und Icons weiterhin
von Bild zu Bild; empfohlen ist FSR 2x.

Neu in v0.9.0-test.29: Der Debug-Lauf zeigt den Weg der Deskriptortabellen in feineren Teilen (die Messung für den
nächsten Schritt).

Neu in v0.9.0-test.28: Die einzelnen Grafikeinstellungen als Stufen wie im Grafikmenü eines PC-Spiels (Minimal bis
Ultra), und das F1-Menü scrollt, wenn sie aufgeklappt sind.

Neu in v0.9.0-test.27: Die Frame-Generierung wechselt im laufenden Spiel (F1: Aus, FSR, 2x, 3x, 4x; wirkt, wenn das
Menü geschlossen wird; die eigenen Stufen nutzen den Hochskalier-Weg von FidelityFX wie FSR), Bewegungsunschärfe ist
ganz aus, die eigenen Messwerte der Schicht liegen nicht mehr über der Anzeige im Steam-Stil, und der Messlauf im
Startfenster heißt **Debug**.

Neu in v0.9.0-test.26:

- **Eigene Frame-Generierung 2x bis 4x** (F1: Frame-Generierung), neben FSR 2x: Bilder aus den letzten zwei Bildern,
  gleichmäßig gezeigt, etwa ein Bild hinter dem Spiel. Schnelle Bewegung zeigt bei niedriger Bildrate Fehler.
- **Grafikmenü mit einzelnen Werten** (F1: Eigene Werte): Sichtweite, Gras, Kleinteile, Texturstufen pro Bild,
  Bildschirm-Spiegelung, Wasserspiegelung, anisotrope Filterung (beim nächsten Start).
- Lange Sitzungen werden nach einer halben Stunde nicht mehr langsamer (Views für den ganzen Lauf behalten,
  Gigabytes Speicher).
- Telefonate, Fernseher und Hall sind zu hören; das Raumlicht verwirft violetten Müll; Spiegelungen und Lens Flares in
  der Qualität des Titels (gesprenkelte Böden, grüne Punkte im Regen).
- Seit v0.9.0-test.25: Texturen bleiben länger auf der Karte (auf- und abtauchende Texturblöcke beim Fahren), weniger
  Arbeit pro Zeichenbefehl, die Rechenarbeit des Titels auf seiner Grafik-Queue.

### Bekannte Probleme

- Unter 30 Bildern pro Sekunde in Schießereien und bei schneller Fahrt (Prozessorzeit pro Zeichenbefehl).
- Räume sind etwas zu hell beleuchtet (Raytracing aus, das Licht wird geschätzt).
- Ein Objekt hinter einer Figur zeigt in einer Cutscene ein Artefakt.
- Bevölkerungs- und Verkehrsdichte lassen sich nicht einstellen: Der Titel hat dafür keine Einstellung.

### Vergleich mit anderen Versionen

| | Leonuesen Dark | [Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI) | [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) | [VIctory-AMD](https://github.com/BackseatDrivers-Unbound/VIctory-AMD) |
|---|---|---|---|---|
| System | Linux, SteamOS (Proton) | Windows | Windows | Windows |
| Paket | Ein AppImage, Launcher, Updates im Programm | Programmdateien | Programmdateien | Programmdateien |
| Gedacht für | RX 6600 XT, 8 GB, ohne Resizable BAR | RX 6600, 8 GB | NVIDIA RTX | AMD |
| Frame-Generierung | FSR 2x, eigene 3x und 4x | keine Angabe | DLSS 2x bis 6x | FSR 3 |
| Grafikeinstellungen | Stufen und einzelne Regler, F1 und Launcher | Skript | F1-Menü | F1-Menü |
| Anzeige | Wie Steam (MangoHud) | keine Angabe | F3-Panel | keine Angabe |
| Raytracing | Aus | keine Angabe | Auf RTX-Karten | Forschung (RDNA 4) |

### Benutzung

1. `Leonuesen-Dark-x86_64.AppImage` aus dem neuesten Release laden und ausführbar machen.
2. Starten: Das Startfenster öffnet sich. Beim ersten Start den Spielordner wählen.
3. **Spielen** startet das Spiel, **Debug** einen Messlauf; Updates erscheinen dort mit eigenem Knopf.
4. **F1** im Spielfenster öffnet das Einstellungsmenü.

Wichtigste Einstellungen (auch in den Menüs):

| Einstellung | Bedeutung |
|---|---|
| `LEONUESEN_FRAMEGEN=0\|1\|2\|3\|4` | Frame-Generierung: aus, FSR 2x (Standard), eigene 2x, 3x, 4x |
| `LEONUESEN_GRAPHICS=maximal\|performance\|game` | Grafik des Titels: niedrigste (Standard), niedrig, wie der Titel sie hat |
| `LEONUESEN_CUSTOM=1` | Die einzelnen Regler über der Stufe |
| `LEONUESEN_UPSCALER=fsr` | FidelityFX als Hochskalierer (schärfer) |
| `LEONUESEN_HUD=0` | Ohne die Anzeige im Steam-Stil |
| `LEONUESEN_CONSOLE=series-x` | Series-X-Profil statt Series S |

Alle Einstellungen, der Verlauf jedes Testbuilds und die Messungen: [docs/HISTORY.md](docs/HISTORY.md).

### Basis und Lizenz

Baut auf [Dark VIctory](https://github.com/darksidexc/Dark-Victory-RX6600-I714700KF-VI) von darksidexc und den Forks
davor auf, bis zu [Marvisak/VIctory](https://github.com/Marvisak/VIctory); einzelne Änderungen aus cool_fox,
VIctory-NVIDIA, VIctory-AMD, fxceless/victory-fork und anderen sind im Quelltext und in
[docs/HISTORY.md](docs/HISTORY.md) genannt. Alle Rendering-Arbeit gehört ihren Autoren. GPL-3.0 (siehe
[LICENSE](LICENSE)); der mitgelieferte wineserver ist aus Wine gebaut (LGPL-2.1-or-later), siehe
[packaging/wineserver](packaging/wineserver/README.md).
