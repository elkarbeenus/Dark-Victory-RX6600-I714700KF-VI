# Leonuesen Dark

**English** · [Deutsch](#deutsch)

## English

Leonuesen Dark runs an Xbox Series title on Linux and SteamOS through Proton, packed as a single AppImage with a
launcher, an in-game settings menu (F1) and updates from inside the program. No game files are included.

### Current state (v0.9.0-test.35)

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

New in v0.9.0-test.35:

- **The guards' protection changes no longer hold their lock**: refreshing the game's memory makes the blocks it took
  read-only again, a call into Wine's memory manager each, and every other thread waited meanwhile, the game's own
  recording threads too (test.31's measuring run: 145 to 183 ms a frame of waiting on all threads). The blocks are now
  noted under the lock and made read-only with it let go; a write that comes meanwhile is told and taken again, and a
  test that writes all the while checks that nothing is lost (`VICTORY_GUARD_OUTSIDE=0`: as before). The Debug run
  switches it on and off every 30 seconds, so that one run measures both.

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

### Aktueller Stand (v0.9.0-test.35)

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

Neu in v0.9.0-test.35:

- **Die Schutzwechsel der Wächter halten ihre Sperre nicht mehr**: Beim Auffrischen des Spielspeichers werden die
  genommenen Blöcke wieder schreibgeschützt, jedes Mal ein Aufruf in Wines Speicherverwaltung, und alle anderen
  Threads warteten so lange, auch die Aufnahme-Threads des Spiels (Messlauf von test.31: 145 bis 183 ms Warten pro
  Bild auf allen Threads). Die Blöcke werden jetzt unter der Sperre notiert und ohne sie schreibgeschützt; ein
  Schreibzugriff in der Zwischenzeit wird erkannt und neu genommen, ein Test mit ständigen Schreibzugriffen prüft,
  dass nichts verloren geht (`VICTORY_GUARD_OUTSIDE=0`: wie bisher). Der Debug-Lauf schaltet es alle 30 Sekunden an
  und aus, sodass ein Lauf beides misst.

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
