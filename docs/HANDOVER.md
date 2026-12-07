# Übergabe für neue Sitzungen – xmem-Linie (Stand 06.12.2026, xmem-v0.1.1-test.7)

Diese Datei wird bei jeder Änderung an der xmem-Linie mitgepflegt. Eine neue Sitzung liest sie zuerst und setzt hier
an: Ziele, Arbeitsweise, Stand, Messwerte, offene Punkte, Plan. Den genauen Inhalt jeder Version beschreibt
`docs/LEONUESEN-XMEM.md` (Abschnitt „Versions“), die Schalter `docs/SETTINGS.md` und `run.conf.default`.
Antworte dem Besitzer immer auf Deutsch, locker und kurz (er liest oft am Handy). Prüfe den Plan selbst kritisch,
eigene bessere Ideen sind erwünscht.

## Projekt
- **Zweig `xmem`** dieses Repos: VIctory-xmem (lobomfz, github.com/lobomfz/VIctory-xmem) mit Leonuesen-Launcher,
  verpackt als `Leonuesen-xmem-x86_64.AppImage` für SteamOS. Eigene Linie, nie in `main` mergen.
- Kern von xmem: „unified memory“. Ein gepatchtes RADV (Mesa 26.3.1, `patches/mesa.patch`) legt den Speicher des
  Titels wie auf der Konsole in die Karte (VRAM + GTT) statt ihn jedes Bild hin und her zu kopieren. Dazu gepatchtes
  vkd3d-proton 71cae091, DXVK-dxgi, DXC, FidelityFX-DLLs. Braucht **Resizable BAR**.
- Besitzer und Tester: elkarbeenus. System: Ryzen 7 5800X3D, **RX 6600 XT 8 GB (PCIe 4.0 x8, ReBAR an)**, 32 GB RAM,
  ASUS B550-F, SteamOS 3.9.5 (Desktop), Proton Experimental, **Steam Controller**. Zwei Monitore: links 1920×1080
  (dort spielt er), rechts 2560×1080. Spieldateien auf einer externen SSD (USB 3.0).
- **Geplant: RX 9070 16 GB** (Bestellung ca. Mitte Dezember 2026, 750-W-Netzteil liegt bereit).
- Repo öffentlich: github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI. **Privates Backup** nach jeder Änderung:
  `git push -f https://github.com/elkarbeenus/test HEAD:xmem` (der Inhalt dort darf ersetzt werden). Hintergrund:
  Take-Two ließ Anfang Dezember per DMCA tausende VIctory-Forks auf GitHub sperren (u. a. Marvisak/VIctory,
  VIctory-NVIDIA). Der Besitzer baut nur für sich.

## Ziele des Besitzers
1. **Series-S-Profil für die RX 6600 XT, Series-X-Profil für die 9070** („vom Grundprinzip“), automatisch erkannt.
2. Auf Series S Richtung **30 fps nativ**, ohne dass das Bild zu sehr leidet („sieht schon aus wie PS3/PS4“).
3. **Besseres Bild**: Schatten nicht zu dunkel, kein Flackern (am Rücken der Figur), Minimap da, keine Artefakte
   am Heck des Autos mit Frame-Gen. Mit der 9070: **„wie das Original“**.
4. **Einfacher, sauberer Launcher**: Einstellungen im Startfenster, F1 im Spiel nur für Kleinigkeiten (FPS-Anzeige).
   Karte erkennen, passende Einstellungen wählen, dem Nutzer sagen, was erkannt wurde.
5. Regelmäßig bei den anderen Forks und PRs schauen, Sinnvolles übernehmen („alle Hebel in Bewegung setzen“).

## Arbeitsweise (vom Besitzer so gewünscht)
- Kleine Schritte: vorbauen und über CI testen (Push auf `xmem`), **ohne Release**.
- Größere Pakete: bauen **und** releasen („wenn wir was bauen, dann auch releasen“), gebündelt statt vieler Releases.
  Sagt er „testen, bauen, releasen“, direkt durchziehen.
- Über **Meilensteine** auf dem Laufenden halten (kurze Nachricht, wenn ein Schritt fertig ist).
- Nach jeder Änderung: `docs/LEONUESEN-XMEM.md` (Versionsliste) und diese Datei pflegen, Backup nach `test`.
- Er schickt Logs (Master-Log neben dem AppImage, `~/.local/share/leonuesen/logs/`), MangoHud-Werte, Screenshots.
  Er verwechselt manchmal Logs verschiedener Builds: Version oben im Log prüfen (`===== Leonuesen xmem vX test N`).

## Feste Regeln
- Niemals Spieldaten in Commits, Issues oder PRs (keine Archive, Programme, Shader, Logs, die sie zitieren).
- Keine Schlüssel, keine Entschlüsselung, keine Schutz-Umgehung, nichts online.
- Doku neutral, ohne Spielnamen („der Titel“).
- **Jede Änderung abschaltbar** (Umgebungsvariable). Ausnahmen bisher: die Shader-Fixes aus xmem-PR #669/#683 und
  die Korrektheits-Fixes #666/#668/#671 (test.6). Wenn etwas schlechter aussieht, als Erstes diese verdächtigen.
- Übernahmen aus Forks einzeln, nie Voll-Merge; Herkunft im Commit nennen (`From xmem PR #N: …`, Co-Authored-By).
- Der normale Updater (main, `releases/latest` = v0.9.0-test.39) darf xmem nie anbieten: xmem-Releases sind
  **Pre-Releases** mit `--latest=false`.
- Commits enden mit `Co-Authored-By:` und der Session-Zeile der Umgebung.

## Bauen und Veröffentlichen
- Lokal geht kein Windows-Build (Linken), aber seit 07.12. ein **Windows-`cargo check`**: die C-Teile von blake3 und
  mimalloc brauchen sonst das Windows-SDK, ein Stub-Compiler/-Archiver legt nur leere Ausgabedateien an
  (`check` linkt nicht). Skripte `cc`/`ar` im Scratchpad: `cc` legt die Datei hinter `-o`/`-Fo` leer an, `ar` die
  hinter `/OUT:` bzw. `*.lib`/`*.a`. Aufruf: `CC_x86_64_pc_windows_msvc=…/cc CXX_x86_64_pc_windows_msvc=…/cc
  AR_x86_64_pc_windows_msvc=…/ar cargo check -p victory-gpu --target x86_64-pc-windows-msvc [--features diagnostics]`
  (~15 s). Vor jedem Push von victory-gpu-Änderungen. Außerdem gehen lokal: `cargo check` in `packaging/menu` (Startfenster, Edition 2021: keine let-chains) und
  `bash packaging/appimage/test_launcher.sh` (Launcher-Tests), `bash -n packaging/appimage/AppRun.sh`.
- **Push auf `xmem`** startet `.github/workflows/xmem-appimage.yml`: Jobs windows (victory.exe + Diagnose-Build),
  mesa (RADV, Cache-Schlüssel aus `build-radv.sh` + `mesa.patch`), vkd3d (Cache aus `VKD3D_COMMIT` + Patches),
  wineserver, menu, appimage (Launcher-Tests, Packen).
- **Release**: `gh workflow run xmem-appimage.yml --ref xmem -f release_tag=xmem-v0.1.1-test.N`
  (Tag-Muster `xmem-vX.Y.Z-test.N`). Nicht mehr über den Zweig `xmem-release/<tag>`: Caches gehören zum Zweig, dort
  wurden RADV und vkd3d jedes Mal neu gebaut, die Treiber-Binärdateien änderten sich und beim Spieler wurden Shader-
  und Pipeline-Caches jedes Mal neu gebaut (bis test.5).
- Release prüfen: `gh api repos/<repo>/releases/tags/<tag>` (prerelease true, zwei Assets AppImage + .sha256,
  Zeile `pipelines-key:`), `releases/latest` muss v0.9.0-test.39 bleiben. Danach Backup nach `test`.
- **pipelines-key** (`build.sh pipeline_key`): Hash der Git-Bäume von `crates/victory-shader`,
  `crates/victory-gpu/src/pipeline`, `shader_cache.rs` plus sha256 von `libvulkan_radeon.so`, `d3d12.dll`,
  `d3d12core.dll`. Steht im AppImage (`share/leonuesen/pipelines.key`) und in den Release-Notes; der Updater sagt
  damit „ohne Pipeline-Neubau“ oder „baut die Pipelines neu, ca. 15–20 Min.“.
- Der Updater nimmt die **höchste** xmem-Version (GitHub sortiert Releases eines Tages nach Tag-Namen).

## Automatisierung auf dem PC des Besitzers (Claude Code lokal, ab 06.12.2026)
Auf seinem SteamOS-PC läuft Claude Code. Es soll selbstständig im Kreis arbeiten: ändern → pushen → CI → Release →
AppImage aktualisieren → messen → auswerten → nächste Änderung, ohne sein Zutun. Er kann jederzeit unterbrechen.
- Repo dort klonen (Zweig `xmem`), `gh` meldet der Besitzer selbst an. Die lokale Sitzung arbeitet **nur im
  privaten Repo elkarbeenus/test, Zweig `auto/lokal`** (Zweige `auto/**` bauen dort per Push, ohne Release;
  sonst `gh workflow run xmem-appimage.yml -R elkarbeenus/test --ref auto/lokal`), AppImage aus dem Artefakt
  `Leonuesen-xmem-AppImage` (`gh run download`). Ins öffentliche Repo pusht sie nicht; Übernahmen von dort nach
  `xmem` entscheidet der Besitzer. Die Backups (`xmem`, `main` in test) bauen dort nicht mehr.
- AppImage: auf der externen SSD neben dem Spielordner (Pfad im Master-Log, Zeile `AppImage:`). Aktualisieren:
  `gh release download <tag> -R elkarbeenus/Dark-Victory-RX6600-I714700KF-VI -p 'Leonuesen-xmem-x86_64.AppImage*'`,
  `sha256sum -c Leonuesen-xmem-x86_64.AppImage.sha256`, das alte als `.bak` behalten, ersetzen, `chmod +x`.
- **Actions-Speicher** (07.12.2026): Build-Artefakte sind nur Zwischenstücke eines Laufs; der Workflow lässt sie
  nach 1 Tag verfallen (das AppImage-Artefakt nach 3). Der Besitzer ließ alle alten (921 Stück, 22 GB) löschen,
  Releases bleiben. Caches (`actions/cache`) zählen nicht zum Speicherkontingent und bleiben.
- **Messen ohne Hände**: `./Leonuesen-xmem-x86_64.AppImage --bench [downtown|drive|walk|replay|none] [Minuten]` (seit test.7):
  kein Startfenster, die gespeicherten Einstellungen, xmem-Benchmark (`VICTORY_BENCH=nort`, mit `LEONUESEN_RT=1`
  `rt`): Enter bzw. A des Pads gehen selbst durch die Startbildschirme, die Route führt die Figur, nach den Minuten
  endet das Spiel selbst. Ergebnisse in `~/.local/share/leonuesen/logs/bench-<Zeit>-<Route>/`: `bench_stats.txt`,
  `screenshot.png` (das letzte Bild mit Panel: ansehen, um das Bild zu beurteilen), `settings.txt` (alle
  LEONUESEN_/VICTORY_-Werte des Laufs); im Master-Log als `bench|`. `--run`: normal spielen ohne Startfenster.
- Der erste Start einer neuen Version übersetzt erst Shader und baut Pipelines (3–4 min, nach Übersetzer-Änderungen
  15–20 min). Läufe dauern länger als ein Befehl warten darf: im Hintergrund starten, Logs abfragen.
- A/B-Vergleiche über Umgebungsvariablen für einen Lauf (z. B. `LEONUESEN_GEOMETRY=1 ./… --bench downtown 5`),
  gleiche Route, je mindestens zwei Läufe; Ergebnisse (nur Zahlen und Einstellungen, keine Logs) unter
  „Messwerte“ hier eintragen.
- Sicherheit: vor dem ersten Lauf `~/.local/share/leonuesen/data` (Spielstände, Einstellungen des Titels) und
  `~/.config/leonuesen` sichern – die Route bewegt die Figur und erzeugt Fahrzeuge, ein Autosave könnte das behalten.
  Kein sudo, keine Systemänderungen, im Spielordner nichts ändern oder löschen, keine Spieldaten oder Logs ins Repo.
  Nie zwei Spiele gleichzeitig (`pgrep -f victory.exe`). Releases nur als Pre-Release per Dispatch.

## Upstream und Forks
- Unser Stand von xmem main: **8c4e663** (05.12., keine neueren Commits bis 06.12. abends) plus eigene Änderungen.
  Historien sind nicht verwandt: Updates per `git diff <alt> <neu> | git apply --3way --index`.
- PRs holen: `git fetch https://github.com/lobomfz/VIctory-xmem +refs/pull/N/head:refs/pr/N`, dann
  `git diff $(git merge-base xm/main refs/pr/N) refs/pr/N > pN.patch; git apply --3way --index pN.patch`.
- **Jede Runde prüfen** (Wunsch des Besitzers): neue PRs/Commits upstream. Bis #770 gesichtet (#737–#770 alle offen; #757 Boden-Wartezeit nachgebaut, #759 DirectStorage-Schnellweg opt-in groß, beobachten). Bis #736 gesichtet (#735 fehlt, #736 nur Eingabe); dazu beobachtet (07.12.): larpcity/larp (gleiche Abstammung, Crates `larp-*`, bis 6308c71) und iceboerg00/larp-amd (bis 52b2746, 4.5.1): meist CPU/Lock-Arbeit und RDNA2-Shaderfixes; Kandidat klein: larp 81f6c0e (Klemm-Shader ohne Atomics je Thread) (07.12.: #733, #720, #723, #726 übernommen; der Rest #709–#734 ist CPU-seitig oder HWRT-Großumbau, bei uns bremst die GPU) (06.12. spät; #704–#708 CPU-seitig bzw. auf #693 aufbauend, für uns derzeit ohne Nutzen: die Karte begrenzt).
  Übernommen (nicht gemergt upstream): #562, #588, #596, #611, #666, #668, #669, #671,
  #673, #679, #683, #680, #688, #690, #692 (test.12); Kandidaten: #693/#695/#697 (Shader-ABI, groß), #672; #563 und #547/#554/#457 kamen mit upstream main.
- Andere Forks (erreichbar 06.12.): Slaktarn700/SlaktarnVI (Licht-Fixes 5177642 übernommen), SandBar-developer/
  VIctory-SandBar (eigener Speicheransatz „Arena“; ff6b72a hat zwei RT-Trims: für die 9070 interessant),
  gamingwithhomie/larp und iceboerg00/larp-amd (eigener Codezweig „larp“, vor allem Windows/NVIDIA; wenig für uns),
  darksidexc/Dark-Victory… (Basis der Dark-Linie), Paradoxo321/rodrion-vi, tsssgoofy/lowtide-vi, Some1sm/clankerVI.
  Nicht mehr erreichbar: Marvisak/VIctory, Belobug, readmet3xt-lab/foxhound, trustno1-coder/VIctory-NVIDIA.

## Aufbau (wo was steht)
- `packaging/appimage/AppRun.sh` – Launcher. Wichtige Funktionen: `card_info` (CARD_NAME/MB/REBAR/GEN),
  `card_changed` (neue Karte: Qualität/Profil auf Auto, F1-Grafik verworfen, `~/.config/leonuesen/card.last`),
  `console_choice` (Auto: Series X ab 12 GB VRAM), `xmem_auto_quality` (RDNA4 ≥15 GB + ReBAR → original, sonst
  high/medium/low), `graphics_preset` (schreibt die settings.xml des Titels), `dark_profile` (alle Umgebungs-
  variablen fürs Spiel: Preset, Monitor, Ausgabe, RT, FSR, Frame-Gen, Experimente), `xrandr_screens`/`screens_arg`,
  `xmem_lsfg`, `xmem_fsr4`, `victory` (Start + Logs), `launcher` (Startfenster), `find_update`.
- Einstellungen: `~/.config/leonuesen/menu.conf` (Startfenster, `MENU_KEYS`; **mit der Dark-Linie geteilt**, daher
  z. B. deren `VICTORY_SHARPEN=1.0` dort) und `~/.config/leonuesen/xmem/menu.conf` (F1-Menü von xmem, Definitionen in
  `run.conf.default`). Reihenfolge: Umgebung > F1 > Startfenster. Ausnahme: Qualität „Original“ ignoriert F1-Preset
  und dessen Grafikwerte.
- `packaging/menu/src/main.rs` – Startfenster (egui): `Values` (from_args/pairs), `picture_rows`, `performance_rows`,
  Karte „DEIN SYSTEM“.
- `presets/*.conf` – xmem-Presets potato/low/medium/high/ultra (LOD, Cull, Schatten, Sichtweite, …).
- Eigene Schalter in der Schicht: `VICTORY_PSO_WAIT_MS`, `VICTORY_TEXTURE_BUDGET_MS`, `VICTORY_PAD_ONLY`,
  `VICTORY_AHEAD_MARK_ALL`, `VICTORY_AMBIENT_CELL_FOLLOW`, `VICTORY_FULLSCREEN_POS`, `VICTORY_LOG_FILE`.

## Stand xmem-v0.1.1-test.7
- Startfenster: Qualität Auto/Original/Schön/Ausgewogen/Schnell/Eigene, Monitor (bei 2+ Bildschirmen), Anzeige,
  Dunkle Bereiche, Spiegelungen, Nachschärfen (CAS), FPS-Anzeige, Raytracing (aus), Konsolenprofil, Frame-Gen,
  Lossless Scaling FG, Bildratenbegrenzung; Experimente: Speicher-Tuning, VRS, Async Compute, Geometrie auf der
  Karte, Nachts hellere Schatten (alle aus).
- Frame-Gen: Series X mit FSR 4 (`VICTORY_FSR_4K`, Direct an), RDNA4 ML-Frame-Gen (`=4`); Series S experimentell
  über den Host-Upscaler (bringt dort keine Zusatzbilder). Lossless Scaling über lsfg-vk (`LSFGVK_PROFILE`).
- Licht: Lichtschätzung statt RT (ambient.rs) mit SlaktarnVIs Fixes (Tiefe statt Stencil, `AMBIENT_MOST` 8,
  `SETTLE` 250,0) und SandBars Zell-Glättung.
- Logs: seit test.5 schreibt die Schicht `victory-…-run.log` (vorher leer: stderr kommt durch Proton nicht an).
- Seit test.7 liegen die gepatchten FSR-3-Frame-Gen-Passes (`bin/fidelityfx/fg-edge`, `fg-vehicle`) im AppImage
  (CI-Schritt „FSR 3 frame-generation passes“ im Job vkd3d). Vorher fehlten sie: Die Fahrzeug-Korrektur (#588) war
  nie aktiv. Programm-Log: „player-vehicle correction active“ bzw. Warnung „no player-vehicle correction“.

## Messwerte (RX 6600 XT, 1080p)
- **06.12. abends (lokale Sitzung, test.7/8, Series S, gespeicherte Einstellungen):** Flug `downtown` 5 min
  15,5 fps (1 % 8,3; Karte oft nur 30–60 % busy, title-main ~75 %, FSR-FG-Threads 60–90 %). Stand (`none`, 2 min):
  Frame-Gen an 20,1/20,1 → aus 25,5/25,8 (+27 %; daher test.9: Series S ohne Frame-Gen). `walk` Frame-Gen aus 28,9.
  Sende-Thread: busy ~48 ms je Bild bei 20 fps (Titel wartet ~32 ms am Present im Flug): nächster Hebel.
- **06.12. spät (test.9, Series S, `none` 3 = 2 min Daten):** Basis 25,3/25,0 fps (1 % 16,9/16,2). Ohne Gewinn:
  Paging 24,0/25,2, wave32 24,1 (erster Lauf Shaderbau), Preset low 25,2 (Bäume unscharf: abgelehnt), 1 Kaskade
  25,0, Takt 16,7 ms 25,2 (1 % 17,6), Takt 0 25,1. **Befund:** Die Karte ist 100 % belegt (`clock busy_percent`),
  der Relay-Thread wartet ~34 ms je Bild auf sie; Preset/Auflösung ändern nichts → feste Arbeit je Bild:
  ~10.800 Dispatches (Mesh ~4.500 à ~2 µs = 9 ms, Compute ~2.500 = 19 ms), ~890 Barrieren-Gruppen des Titels je Bild,
  ~710 davon warten (687 auf „alle Shader“). test.10 misst mit `VICTORY_WAITS=none|compute`, was die Wartepunkte
  kosten (nur Messung, Artefakte). Bei großem Abstand: korrektes Verengen (nur auf Stufen warten, die seit dem
  letzten Warten liefen).
- **06.12. Nacht (test.10–13), Ergebnisse:** `VICTORY_WAITS=none` ~29 (Bild weiß, an der 30er-Grenze),
  `=compute` 26,0 vs. 25,0 → Wartepunkte kosten ~3 ms, korrekt holbar nur ~1–2 %. Kartenplatz für Titelspeicher
  (`VICTORY_CARD_FOR_TITLE_MB` 2048/2560, Pool wandert auf die Karte, VRAM 4,8→5,9 GB): 25,0/25,2 vs. 25,3 → kein
  Speicher-/PCIe-Engpass (Link ist PCIe 4.0 **x16**). Engine-Einstellungen (#680, `VICTORY_RAGE_SETTINGS`): Effekte
  aus 25,5, Schatten aus 25,2 vs. 25,4 → **nicht qualitätsgebunden**. Karte dabei 2,6 GHz, 96 % busy, nur ~72 W von
  130 W: das Frontend (≈10.800 kleine Draws/Dispatches je Bild, ~2 µs Fixkosten) begrenzt. Folgerung: Qualität
  bleibt hoch; Hebel sind weniger Aufrufe/Zustandswechsel und Frame-Gen. **Lossless ×2** (lsfg-vk 2.0, eigene
  Lossless.dll): nativ ~24,4 statt 26,5 in der ruhigen Phase → ~48 fps Ausgabe; ab test.14 zählt HUD/Bench das
  (`LSFG x2: N FPS out`, `output_average`). Startfenster des Besitzers auf `LEONUESEN_LSFG=2`, `FRAMEGEN=0` gestellt.
- **06.12. ~22:45 (test.13/14):** Root-Bind-Cache (#677) 23,9 vs 24,0: aus. Lossless ×2, zwei Paare: Ausgabe
  45,9–47,2 fps; fester Takt 40 ms ohne Wirkung (Paare widersprüchlich). Renderskala 0,5: 26,8 (+7 % bei −44 %
  Pixeln) → Fixkosten je Aufruf dominieren; Skala 1,0 stürzt auf Series S ab (exit 3). **Offen/nächster Schritt:**
  Lossless Performance-Modus + Flow 0,75: Ausgabe 47,2 vs. 46,8 → kein Gewinn, Standard bleibt. Weiter (07.12.):
  Treiber-Schalter ohne Build testen (`RADV_PERFTEST=cswave32`, `RADV_DEBUG=nobinning`), dann Fixkosten je
  Draw/Dispatch in RADV bzw. vkd3d.
- **07.12. früh (test.14–17, Route `stand`: Mittag + Sonne fest, Läufe jetzt vergleichbar):** `cswave32` 23,3 vs 23,4,
  `nobinning` 22,4: aus. test.17 Basis 24,8 / 24,8 / 24,5. `VICTORY_SKIP_BUFFER_BOUNDS=1` 25,5 / 24,8 / 25,5
  (+2,3 % im Mittel, nimmt eine Schutzprüfung weg → bleibt Schalter, nicht Standard; erster Lauf übersetzt alle
  Shader neu, ~20 min). `VICTORY_SKIP_MEM_FAULTS=1` 24,5, `VICTORY_PARTS_ONE_CALL=1` 24,9,
  `VICTORY_INDIRECT_SINGLE_RECORD=1` 24,4: kein Gewinn. Upstream #720/#723/#726 abgeschaltet 24,5: schaden nicht,
  bleiben an. **Ein Absturz** im Standardlauf (0xc0000005 Lesen im Titel, `victory-image+0x3e7c5`, nach ~3,5 min,
  1 von 8 Läufen auf test.17, Stelle vorher nie gesehen): beobachten; kommt er wieder, zuerst mit
  `VICTORY_DEPTH_TWIN_SKIP=0 VICTORY_RASTER_DEDUP=0` gegenprüfen, sonst test.15. FSR-Framegen direkt (coil111/
  SlaktarnVI) ist schon drin; auf Series S erzeugt es keine Bilder → für die 6600 XT bleibt Lossless der Weg.
  Kleine Schalter sind ausgereizt; nächster großer Schritt: Fixkosten je Draw/Dispatch (Pipeline-/Zustandswechsel
  je Bild zählen, dann gezielt bündeln). Renderer-Thread wartet 2–6 ms je Bild auf das Fault-Lock (~58 Faults/Bild).
- **Messen**: `runs/ab.sh` (nimmt je Lauf Takt/Last/Watt der Karte lesend mit: `runs/<label>.clk`) im lokalen Ordner (nicht im Repo) startet Läufe nacheinander, `LEONUESEN_IN_TERMINAL=1`
  (sonst bleibt je Lauf ein Konsolenfenster mit `--hold` offen). Eigene Runde: `--record` (Besitzer spielt sie
  einmal), dann `--bench replay 3`. Das Spiel lädt nicht am Speicherort, daher setzt replay an den Aufnahme-Start.
- Series X: ca. 14–22 fps nativ, 28–40 mit Frame-Gen. Series S: 18–25; mit Spielgrafik „game“ + Async Compute
  22–32. Fahren: 14–24.
- Karte 97–99 % ausgelastet, aber nur 60–80 W; VRAM 7,4 von 8 GiB, GTT 12,5–13,6 GiB. Annahme: die Karte hungert
  am Speicher des Titels, der über PCIe x8 aus dem GTT gelesen wird (`VICTORY_GEOMETRY_ON_CARD` zielt darauf).
- Vorbereitung beim ersten Start einer Version: Shader 1:24 min, bekannte Pipelines 2:28 min. Nach einer Änderung
  am Shader-Übersetzer alles neu: ca. 15–20 min (test.2: 18:49).

## Offene Punkte (Stand 06.12. abends)
- **test.6/test.7 ungetestet**: Shader-Fixes, Geometrie auf der Karte, Nachschärfen, Nachtlicht, FG-Passes.
- **Artefakte am Heck des Autos mit Frame-Gen**: wahrscheinliche Ursache gefunden (06.12.): Die gepatchten
  FG-Passes fehlten im AppImage, die Fahrzeug-Korrektur (#588) war nie aktiv; in test.7 behoben. Mit dem
  Programm-Log bestätigen („player-vehicle correction active“). Gegenprobe sonst: `VICTORY_FIDELITYFX_FRAMEGEN_DIRECT=0`.
- **„Sieht nicht wie Original aus“**: Ohne RT ersetzt die Lichtschätzung das indirekte Licht, das kann nicht wie
  das Original aussehen; RT ist auf der 6600 XT teuer. Dazu stand in seinem F1 noch `VICTORY_PRESET=medium` und
  `VICTORY_SHADOW_CASCADES=1` (überstimmt „Schön“ im Startfenster). Vorschlag offen, **Entscheidung des Besitzers
  ausstehend**: Startfenster gewinnt immer gegen das F1-Preset (F1-Grafik nur bei „Eigene“).
- Flackern am Rücken der Figur: Zell-Glättung (test.2) unbestätigt; SlaktarnVIs Anti-Flicker (`VICTORY_ANTI_FLICKER`)
  nicht übernommen (Descriptor-Code ändert sich zu oft).
- Series-S-Frame-Gen bringt keine Zusatzbilder; Wirkung von Lossless Scaling unklar (die Overlays zählen dessen
  Bilder nicht).
- Feinere Pipeline-Cache-Schlüssel (nicht jede Übersetzer-Änderung soll alles neu bauen) – vorgemerkt.

## Agenda mit Meilensteinen (ab 07.12.2026, vom Besitzer freigegeben: „Du bist der Chef“)
Ziel: **30 fps nativ auf der 6600 XT** (Series S, 1080p), Bild korrekt und scharf, keine Abstürze. Danach Lossless
×2 auf 50–60. Regeln dazu: je Runde **ein** Build (alles bündeln), Läufe nur auf `stand`, ein Paar je Variante,
zweites Paar nur unter 5 % Unterschied. Was nichts bringt, wird hier mit Zahl abgehakt und nicht wieder angefasst.

- **M0 Messbasis** ✅ (07.12.): Route `stand`, Basis test.17 = 24,7 fps, 1 %-Tief ~16. Kleine Schalter ausgereizt
  (Liste unter Messwerte).
- **M1 Stabilität im Blick** (läuft mit): `ab.sh` zählt neue Einträge in `crashes.log` je Lauf. Absturzquote
  je Version in die Versionsliste. Zwei gleiche Abstürze → sofort eingrenzen, vor allem anderen.
- **M2 Wohin gehen die ~32 ms Fixkosten?** Zähler je Bild: Pipeline-Wechsel, Root-Signatur-/Tabellen-Wechsel,
  Render-Pass-Brüche, Barrieren, Faults und das Fault-Lock (2–6 ms Warten im Render-Thread). Ergebnis: eine
  Rangliste der Kosten. Ziel heute.
  **Ergebnis 07.12. (Diagnose-Build, `VICTORY_PASS_SAMPLE=1`, je 32. Aufruf mit Zeitstempeln):** Karte 38,2 von
  41 ms belegt (1,6 ms Leerlauf, `VICTORY_CARD_SPANS=1`). Spiel-Compute ~17 ms in ~2 000, Mesh ~11 ms in ~4 500
  (~2,4 µs je Aufruf = fast nur Grundkosten), Draws ~4,5 ms in ~800, Barrieren 0,4 ms in ~930 (billig).
  Compute flach verteilt (keine Pipeline über 1 ms). → Hebel: Mesh-Aufrufe bündeln (M4 vorgezogen), dazu
  allgemein billigere Übersetzung je Zugriff.
  **Mesh-Läufe (test.18):** 4 400 Mesh-Aufrufe/Bild, 3 160 direkt nach einem der gleichen Pipeline (ohne Barriere
  dazwischen), aber 0 mit gleichen Root-Konstanten und 0 mit Argumenten direkt dahinter; ~6 Gruppen je Aufruf.
  Bündeln geht nur als „ein Aufruf, jede Gruppe sucht ihren Teilaufruf“ im Übersetzer; test.19 zählt, wie viele
  Wörter sich unterscheiden (Entscheidungsgrundlage).
  **test.19:** Nachbarn gleicher Pipeline unterscheiden sich in 1–4 von ~19 Wörtern (Positionen 9–19), Länge immer
  gleich. Mittlere Lauflänge nur ~3,2. Annahme: Grundkosten je indirektem Aufruf = Argumente holen durch den
  Befehlsprozessor; test.20 prüft das (direkt vs. indirekt) und die Lauflängen. **Plan M4 bei Bestätigung:**
  Mesh-Shader-Variante im Übersetzer (Gruppe → Teilaufruf über Tabelle, Nutzerwörter aus Tabelle statt
  Root-Konstanten, lokale Gruppennummer), Laufzeit sammelt Läufe gleicher Pipeline (Flush in `with_state` bei jedem
  anderen Listenaufruf), der Klemm-Durchgang je Fenster schreibt Präfixsummen, Gruppentabelle und Gesamtzahl,
  dann ein indirekter Aufruf je Lauf. Schalter `VICTORY_MESH_MERGE`. Alternative geprüft: ExecuteIndirect mit
  Root-Konstanten je Eintrag (vkd3d DGC, RADV kann `VK_EXT_device_generated_commands`), aber bei Läufen von ~3
  frisst die DGC-Vorverarbeitung den Gewinn.
  **test.20:** indirekt ~1,9 µs je Mesh-Aufruf, direkt ~3,5 µs → Argumente holen ist nicht die Grundgebühr
  (Annahme widerlegt). Lauflängen je Bild: 774×1, 247×2, 161×3–4, 57×5–8, 52×9–16, 23×17–64, 10× länger.
  test.21: Obergrenzen-Test `VICTORY_MESH_RUN_DROP=1` (Nachfolger weglassen); bringt er wenig, ist M4 verworfen.
  **test.21 Obergrenze:** `VICTORY_MESH_RUN_DROP=1` 26,6 vs. 24,6 (+8 %, ~70 % der Mesh-Aufrufe samt Arbeit
  weggelassen) → Bündeln brächte höchstens +3–4 %: **M4 verworfen** (07.12.). Die Karte wartet auf Speicher
  (72 von 130 W): nächster Hebel ist der Weg eines Titel-Speicherzugriffs im Übersetzer (Seitentabelle →
  Deskriptor → Daten, bis zu drei Zugriffe nacheinander) = neuer M3.
  **Neuer M3-Kandidat (test.22):** `VICTORY_FLAT_MEMORY=1` aus clankerVI c8589c9: Titel-Speicher über die flachen
  2-GiB-Fenster der Buffer-Records statt Seitentabelle → Deskriptor → Daten. Danach ggf. clankerVIs
  `memory_flat.rs` (Lese-Läufe teilen eine Ansicht, eine Waterfall-Schleife statt einer je Load).
  **test.22:** `VICTORY_FLAT_MEMORY=1` 24,5 / 24,3 vs. Basis 25,0 / 24,7 → kein Gewinn, bleibt aus (Seitentabelle und
  Fault-Zweig sind nicht teuer). Nächster Test ohne Build: `VICTORY_REUSE_GUEST_PAGES=1` (vorhanden, im Cache-
  Schlüssel; Zugriffe auf dieselbe 64-KiB-Seite teilen Eintrag und Ansicht, verwandt mit clankerVIs `memory_flat.rs`).
  **07.12. mittags:** `VICTORY_REUSE_GUEST_PAGES=1` 24,9 vs. 24,6 (Rauschen). `LEONUESEN_ASYNC_COMPUTE=1` (Spiel nutzt
  seine Compute-Queue, wir schicken trotzdem alles auf eine Host-Queue) 23,9 vs. 24,6. Befund: alles läuft über
  `host.queue` (eine DIRECT-Queue); jede Titel-Barriere wird `SyncAfter=ALL_SHADING`, RADV lässt die Karte an jeder
  Compute-Barriere leerlaufen → innerhalb einer Queue keine Überlappung möglich (WAITS=none: +16 %, aber weißes Bild).
- **M3 neu: echtes Async Compute (`VICTORY_ASYNC_QUEUE=1`, braucht `LEONUESEN_ASYNC_COMPUTE=1`).** Design, damit die
  Lande-Logik (ein Fence, fortlaufende Nummern, `fence ≥ n` = gelandet) unverändert bleibt:
  A1 Host bekommt eine COMPUTE-Queue + eigenen Fence `cfence`. A2 Titel-Listen der Compute-Queue (`List.kind` 2)
  werden als COMPUTE-Host-Listen angelegt (eigener Pool, Preludes ebenfalls COMPUTE); Barrieren darin nur mit
  Compute-Stufen. A3 Submissions der Titel-Compute-Queue (`behind::Job::Run/Joined` mit dieser Queue): Listen auf
  die Compute-Queue, `Signal(cfence, c)`, dann auf der Haupt-Queue `Wait(cfence, c)` und wie bisher
  `Signal(fence, n)`: die Nummerierung bleibt geordnet, Compute überlappt mit dem Grafik-Rückstand auf der Karte.
  A4 Wert-Wartepunkte über Queue-Grenzen: in Phase A per CPU gehalten (wie heute bei nicht erfüllten); Phase B:
  GPU-seitig per `Wait(cfence, c)`/Gegenrichtung statt Rundreise. A5 Zähler je Queue (Submissions, Halte-Zeiten).
  Risiken: Hänger (Fence-Wait nie erfüllt), Listen-Inhalte, die auf COMPUTE nicht erlaubt sind (Grafik-Zustände in
  Preludes), Bildfehler durch fehlende Abhängigkeit. Lokal nicht kompilierbar (blake3/mimalloc brauchen das
  Windows-SDK) → jede Runde über CI.
  **Umsetzung test.23 (Phase A):** statt `Wait(cfence)` auf der Haupt-Queue (würde den Grafik-Rückstand blockieren)
  eine dritte, leere Join-Queue: jede Queue signalisiert ihren eigenen Fence mit der Submission-Nummer, die
  Join-Queue wartet in Nummernreihenfolge darauf und setzt `fence`. Wartepunkte, die ein Flug der anderen Queue
  erfüllt (`late_met_known`, `late_fence_met`), merken sich dessen Nummer (`DEP`); die nächste Submission der
  anderen Queue wartet auf der Karte darauf. Compute-Listen: eigener Typ in IDLE-, Back- und Prelude-Pool,
  Barrieren nur Compute-Stufen, Tiefen-Zwillinge ausgelassen (gezählt). Statistik-Zeile „async queue per frame“.
  **Ergebnis test.23 (07.12. ~10:00, `stand`):** Compute-Queue 24,5 / Basis 23,9 / Async alt 25,1 fps (alles im
  Rauschen), kein Absturz, kein Hänger, `twins_left_out=0`, `mixed=0`. Je Bild ~46 Submissions Haupt-Queue, ~48
  Compute-Queue; Compute wartet ~24×/Bild auf Haupt, Haupt ~20× auf Compute → kaum Überlappung. Grund (vermutet):
  `DEP` war grob, auch Wartepunkte, die ein Flug der *eigenen* Queue erfüllt, ließen die andere warten. test.24 gibt
  der Lane die wartende Queue mit (`Work::asking`), solche zählen als `same_queue` statt zu warten.
  **test.24:** nur ~5 der ~44 Queue-Waits je Bild waren unnötig (`same_queue`), die übrigen sind echte
  Abhängigkeiten des Titels → Async bringt hier keine Überlappung (24,2 vs Basis 24,4). M3-Async abgehakt (Schalter bleibt).
- **M3b Barrieren verengen (test.25, `VICTORY_NARROW_WAITS=1`):** je Liste merken, was seit dem letzten Warten lief
  (Compute, Draws, speichernde Draws); eine Barriere wartet nur darauf, ganz ohne entfällt sie. Grundlage: 711 von 905
  Barrieren je Bild warten auch auf Draws; `WAITS=compute` +4 %, `WAITS=none` +16 % (Obergrenze, Bild falsch).
  Korrekt, weil Arbeit vor dem letzten Warten fertig und sichtbar ist; Kopien/Clears/Resolve/eigene Pässe zählen als alles.
  **Ergebnis test.25 (07.12. ~10:50):** je Bild 207 Wartepunkte unverändert, 484 verengt (meist ohne Draws), ~40
  entfallen – aber 24,2/24,3 gegen Basis 24,6/25,0 (−2 %, beide Paare), kein Absturz. Abgehakt, Schalter bleibt aus.
  **Folgerung aus M3/M3b:** Die Wartepunkte sind echte Compute→Compute-Abhängigkeiten (Async: echt; Verengen: Grafik-
  Drains kosten nichts). Was bleibt, ist die Arbeit je Aufruf selbst → nächster Hebel ist der Shader-Übersetzer
  (Registerdruck/Occupancy, Kosten je Speicherzugriff) der teuersten Compute-Pipelines.
  **Shader-Befund (07.12. mittags, ohne Build):** Treiber-Statistik (`RADV_DEBUG=shaderstats,nocache`, ein Lauf) und
  Offline-Zählung aller 2 763 bekannten Compute-Shader (`runs/tools/known_census.rs`, als Example nach
  `crates/victory-shader/examples/` kopieren; liest `known-shaders.bin`, übersetzt unter Linux in ~40 s, mit
  `VICTORY_SHADER_CENSUS=1` die DXIL-Befehle nach Art). Ergebnis: Die großen Shader (591 über 15 000 Befehle,
  bis 46 000) sind schon auf der Konsole groß; die Karte bekommt ~1,5 Befehle je Konsolenbefehl (70 000 vs. 46 000),
  keine ausgelagerten VGPRs, kein Scratch (142 Compute-Shader lagern SGPRs aus). **Aber Register:** Konsole 128–146
  VGPRs, Karte 192–256 → 4–5 statt 6–7 Wellen je SIMD. Speicherzugriff (Seitentabelle, Grenzen, Faults) macht nur
  ~5 % der DXIL-Menge (`SKIP_BUFFER_BOUNDS` −4,7 %, `FLAT_MEMORY` −0,4 %, `SHADER_OPT=127` −2 %); der Rest ist die
  Rechenübersetzung (3,5 DXIL-Befehle je Konsolenbefehl, davon 0,6 Bitcasts, 0,85 Selects). Offen: ob die großen
  Shader die heißen sind → test.26 misst die Kartenzeit je Shader (`VICTORY_PASS_SAMPLE_SHADERS=1`, Diagnose-Build).
  **Ergebnis test.26 (07.12. ~11:40, Diagnose-Build 23,1, Basis 24,7, kein Absturz):** Die großen Shader sind
  **nicht** die heißen: alle über 15 000 Befehle zusammen 0,29 ms je Bild. Die teuersten Compute-Aufrufe sind
  mittelgroß (1 400–6 300 Konsolenbefehle, 63–144 VGPRs, meist ein Aufruf je Bild, je 0,15–0,9 ms; Spitze
  `22f49712…` 0,89 ms), Mesh verteilt sich auf viele Pipelines (je ≤0,27 ms bei 100–300 Aufrufen). Kein einzelner
  Shader lohnt einen Sonderweg; Übersetzer-Gewinne gehen nur allgemein (z. B. `v_mul_legacy_f32`, Selects) und
  wirken auf beiden Karten. (`game: draw` an zwei Stellen noch ohne Shader-Namen, 1,95 ms in ~260.)
  **Lokaler Windows-Check geht jetzt** (`cargo check --target x86_64-pc-windows-msvc` mit Stub-C-Compiler/Archiver
  für blake3/mimalloc, siehe Arbeitsweise): Compile-Fehler kosten keine CI-Runde mehr.
- **M3 Größten Posten abbauen**: z. B. Render-Pass-Brüche/Barrieren zusammenlegen, gleiche Zustände nicht neu
  setzen, Fault-Lock entschärfen. Ziel: +10–15 % (≈ 27–28 fps). Jede Änderung abschaltbar, Screenshot-Prüfung.
- **M4 Zweiter Posten / größerer Umbau**: Bündeln gleichartiger Mesh-Draws (ExecuteIndirect mit mehreren
  Einträgen) oder, falls M2 es nahelegt, clankerVIs Vulkan-Backend prüfen. Ziel 30 nativ.
- **M5 Lossless ×2 ≥ 50 stabil**: fällt mit M3 ab (heute 46–47 bei ~23,5 nativ).
- **Qualität „Spiel“ (test.27, Besitzer 07.12. mittags: „Stabilität, Grafik aufgebohrt, Spiel-Einstellung sehr
  getreu, Series S und X, auf der 6600 XT testen, schön wenn die 9070 kommt“):** `LEONUESEN_QUALITY=game` = Original
  (kein Preset, Bildschirmauflösung, FSR Qualität auf Series X) + Spielwerte des Titels komplett zurück + nur
  AF 16×, Textur-Nachladen 10/Bild, Compute auf der Grafik-Queue. Auto auf RX 9000 → Spiel. Getestet trocken
  (Übergang Ausgewogen → Spiel → Original an einer Test-settings.xml). Messung auf der 6600 XT: siehe Messwerte.
  **9070-Ziel (Besitzer 07.12.): 60 fps mit Frame-Gen, nativ 30 stabil.** Profil RX 9000: FSR 4 + ML-Frame-Gen ×2 und
  Bildratenbegrenzung 60 (`LEONUESEN_FPS_LIMIT=60`, zählt Frame-Gen-Bilder) → gleichmäßig 30 nativ, 60 Ausgabe.
  Alternative Lossless ×2. Startfenster: Begrenzung Auto/Aus/20/24/30/60, ein ausdrückliches Aus bleibt aus.
  **Messung test.27 (07.12. ~15:00, 6600 XT, `stand`):** Spiel Series S 23,2 (1 % 14,0), Spiel Series X 21,0 (1 % 12,9,
  VRAM 5,8 GB), Spiel S + Lossless ×2 23,0 → **46,1 Ausgabe**, Basis (Auto = Ausgewogen) 24,5. Spiel zeichnet ~8 000
  statt ~5 200 Draws je Bild (mehr Ferne: Boote, Inseln), Bild sauber (Screenshots verglichen). 7 min Series X Spiel
  ohne Absturz (Route `downtown` stoppte: „ground at the corner did not load in 60 s“ → Lauf stand am Startpunkt;
  Route-Problem, kein Absturz). 0 Abstürze in 5 Läufen. Spiel kostet auf der 6600 XT nur −5 % (S) bzw. −14 % (X).
- **test.28 (07.12. abends, Besitzer: „Spiel auf der 6600 XT Standard, wenn das gut läuft; teste das“):** Auto auf
  RX 6000 mit 8 GB → Spiel (`LEONUESEN_AUTO_SPIEL=0` = alt, Ausgewogen); Startfenster des Besitzers von Ausgewogen auf
  Auto gestellt (`menu.conf`, Sicherung daneben). Messung (nativ, Series S): Stand 23,2 vs 24,5, Laufen (`walk`) 26,9 vs
  28,9 (1 % 15,6 vs 18,0). Mit `tools/run-frames.py`: nach der ersten Minute gleich viele Ruckler ≥100 ms wie
  Ausgewogen (~2/min beim Laufen); in der ersten Minute nach dem Laden deutlich mehr (42 vs 8, mehr Nachladen). Im
  Stand sitzt Spiel S knapp unter 25 (Median 23,7–24,2; 5-s-Fenster unter 25: 73–86 % gegen 38 % bei Ausgewogen).
  11 min Spiel S + Lossless ×2: 45,8 Ausgabe (1 % 30,5), 0 Fehler. Die Routen `downtown`/`drive` gaben nach 60 s ohne
  Boden auf → `VICTORY_BENCH_GROUND_WAIT` (upstream #757 nachgebaut), `--bench` 180 s.
- **test.28 installiert, Startfenster auf Auto → „quality: Spiel (start window: auto, card 8176 MB, ReBAR on)“.** Mit
  180 s Bodenwartezeit scheiterten `drive`/`downtown` trotzdem: Ursache die 300 m Haltehöhe (`walk` senkt nach 15 s auf
  40 m und lädt am selben Punkt in 17 s) → test.29 senkt auch dort (`VICTORY_BENCH_HOLD_LOW`). Die beiden Stand-Läufe
  (je 9 min, Spiel S + Lossless ×2): 22,7/21,8 nativ, 45,5/43,6 Ausgabe, 0 Fehler.
- **test.29 (07.12. ~17:40, Routen laufen wieder echt, Auto = Spiel S, Lossless ×2):** `drive` 24,3 nativ / **48,6
  Ausgabe** (1 % 31,3), Ruckler ≥100 ms 3,4/min, gleichmäßig 23,7–25,0 je Minute. `downtown` (schneller Stadtflug,
  viel Nachladen): Spiel 20,3 / 40,7 (1 % 15,3), ≥100 ms 37,7/min, 5-s-Fenster unter 20: 39 von 75; Ausgewogen
  23,2 / 46,5 (1 % 17,8), 20,9/min, 23 von 74. → Spiel kostet beim Fahren kaum etwas, im Stadtflug −13 % und fast
  doppelt so viele Ruckler. 0 Fehler, 0 Abstürze in allen Läufen. Spiel bleibt Standard für den Spieltest des
  Besitzers; danach entscheidet er (Ausgewogen per Startfenster oder `LEONUESEN_AUTO_SPIEL=0`).
- **Spieltest des Besitzers (07.12. 18:26–18:28, Spiel S + Lossless ×2, Stadt mit Auto):** nativ 18–20 (5-s-Tief
  13,8), Ausgabe zeitweise ~30, ~8 000 Draws je Bild; Besitzer unzufrieden („mit Lossless teilweise bei 30“). →
  Startfenster zurück auf Ausgewogen (`menu.conf`, Sicherung daneben), Auto auf RX 6000 wieder Ausgewogen
  (`LEONUESEN_AUTO_SPIEL=1` = Spiel; ab dem nächsten Build, test.29 hat noch Auto = Spiel). Hebel für Stadt: Draws/
  Sichtweite; Ziel bleibt M5 (Lossless ×2 ≥ 50).
- **PAUSE (Besitzer 07.12. 18:35):** Arbeit ruht, bis upstream/larp/larp-amd neue Ansätze für die Stadt liefern
  oder die 9070 eingebaut ist. Stand: test.29 installiert, Startfenster Ausgewogen; letzter Commit (Auto auf RX 6000 =
  Ausgewogen) noch ungebaut – beim nächsten Build mitnehmen. Beim Wiedereinstieg: upstream ab #771 sichten, larp ab
  v1.2.3, larp-amd ab 4.5.1; bei 9070: Kartenprofil prüfen (Spiel, Series X, FSR 4 + ML-FG ×2, Limit 60).
- **Machbarkeit „Konsolen-Code direkt auf RDNA2“ (07.12. abends, Besitzer: „von Grund auf neu für die 6600 XT“):**
  Bericht `docs/NATIVE-ISA.md`. 98,9 % der 44 Mio. Befehle gfx1032-gültig, Rest gleich lang ersetzbar
  (`v_mac/mad/madak_f32` → `fma`-Varianten, VOP3-`v_nop`); Compute ohne Scratch/GDS, ≤14 User-SGPRs; Adressen per
  RADV-Arena an der Titeladresse; Bilder mit XOR-Swizzle (Series S 4 Packer, Karte 8) über Schatten-Deskriptoren.
  Schätzung Compute-Pfad 24 → 28–32 nativ, nur RDNA2. Werkzeuge lokal: `runs/tools/isa_dump.rs`, `isa_compare.py`.
- **Zwei Linien ab 07.12. abends** (Besitzer: „Ja, so machen“): siehe `CLAUDE.md`. Build/Launcher/Workflow lesen
  `packaging/appimage/LINE` (fehlt = xmem): Dateiname `Leonuesen-<line>-x86_64.AppImage`, Cache `cache-<line>`,
  Master-Log-Link `Leonuesen-<line>-master.log`; Tags `(xmem|6600xt)-vX.Y.Z-test.N`.
- **6600xt Schritt 2a getestet (07.12.):** `RADV_UM_IDENTITY=1` legt die Arena auf die Titeladressen (0x400000),
  fps und Bild unverändert (28,0 / 27,9 nativ, walk). Weiter mit Schritt 2b (rohe Compute-Pipelines), siehe
  `docs/NATIVE-ISA.md`.
- **6600xt Schritt 2b Treiberteil (07.12. abends):** vkd3d packt einen `VNAT`-Blob als leeren SPIR-V-Compute-Shader
  (Blob hex in `OpSourceExtension`, weil Wine unbekannte `pNext`-Strukturen verwirft), RADV setzt Konsolencode samt
  SGPR-Vorspann ein. Ohne Blob unverändert. Emulatorteil (`VICTORY_NATIVE_CS`) folgt.
- **6600xt Schritt 2b Emulatorteil geschrieben (07.12. abends):** `native_cs.rs` (Schattentabellen aus V#s unter 4 GiB,
  SGPRs aus Root-Argumenten, Abzweig in `dispatch_now`). Windows-Check grün, im Spiel noch ungetestet.
- **6600xt Schritt 2b getestet (07.12., `6600xt-v0.1.0-test.3`, none 3 min):** Konsolen-Compute läuft im Spiel,
  ~1 Mio. Dispatches als Titelcode, keine ERROR-Zeilen, Bilder gleich. Kalt 23,6 vs. 24,4 fps (Native-Lauf baute
  die Caches), warm 24,2 (1 % 16,1) vs. 24,2 (16,2): neutral. Die reinen Puffer-Programme sind billig; Gewinn erst
  mit Bild-/Heap-Programmen (Schritt 2c).
- **6600xt test.4 (Messbau vor Schritt 2c):** Diagnose-Bench (`LEONUESEN_BENCH_DIAG=1 VICTORY_PASS_SAMPLE=1
  VICTORY_PASS_SAMPLE_SHADERS=1`) nennt Compute-Zeit je Programm als „game: compute native“ bzw. „game: compute
  kept (<Grund>)“; Log zählt Programme je Ablehnungsgrund und zeigt einmal die Bytes eines vkd3d-Textur-Deskriptors
  (eingebettete 64-Byte-Slots auf RDNA2?). Ziel des Besitzers: stabil 30 auch beim Gehen mit Kamera → walk messen.
  **Ergebnis (walk, Diagnose):** vkd3d hält echte GFX10-T# (64-Byte-Slots, Sampler 16; RGBA8 = Format 56, Typ 2D).
  Nativ je Aufruf 7–25 % schneller (31 vs. 40, 60 vs. 65, 119 vs. 158 µs). Compute-Zeit (Stichprobe): direkt ~1 140
  (Sampler-Tabellen 56 %, Heap/bindless 36 %, Bilder 7 %, nativ 1 %), indirekt ~760, Mesh ~810, Draws ~650.
- **6600xt test.5 (Schritt 2c):** Bilder und Sampler in Tabellen nativ. `HostHeap::hardware` hält beim Schreiben
  jedes Slots (`copy_to`, aus der Staging-Kopie) die Kartenbytes; vor dem Dispatch macht `record_tables` die Texturen
  bereit wie für die Übersetzung. Nur wenn die Heap-Schritte 64/16 sind; `VICTORY_NATIVE_CS_IMAGES=0` schaltet ab.
  Offen danach: indirekte Dispatches, Heap-Programme (bindless).
  **Ergebnis test.5:** walk 29,3 / 1 % 18,3 und 19,2 (zwei Läufe) gegen 28,0 / 16,9; none 25,6 / 17,5 gegen 24,4 / 16,1;
  Flimmern still gleich (0,57/0,58), kein Absturz. **Bildfehler:** die Leiter auf dem Balkon (none, along-060/090) ist
  hell und ohne Schmutzschicht, in allen anderen Läufen dunkel. Ursache vermutlich: der native Weg meldete nicht
  `buffers_written` (die folgenden Barrieren warteten nicht auf seine Schreibzugriffe) und ließ für reine
  Puffer-Programme die Tabellen-Vorbereitung aus. **test.6:** beides nachgezogen; Shader mit Licht-/Probe-Pässen
  und der Strukturbauer bleiben übersetzt. Leiter-Ausschnitt vergleichen (along-060/090, x 1340–1860, y 640–1080).
  **Ergebnis test.6:** Leiter wieder richtig (dunkel, verschmutzt), ~1 Mio. Dispatches nativ, kein Absturz. Aber walk
  28,2 / 1 % 17,4 nativ **gleich** wie übersetzt (28,2 / 17,4), none 24,0. Der Gewinn von test.5 kam also vom
  fehlenden Warten der Barrieren nach Compute (falsch, Bildfehler), nicht vom schnelleren Code. Befund daraus: die
  Barrieren nach Compute kosten auf der 6600 XT ~1,3 fps / ~1,5 fps im 1 %-Tief; ein Teil davon ist nötig (Leiter).
  Hebel für beide Linien: Barrieren enger (nur die Ressourcen, die ein Dispatch schreibt und der nächste liest),
  statt mehr Programme nativ. Native Compute bleibt als Schalter (aus), Ausbau (indirekt, bindless) zurückgestellt.
- **Spieltest des Besitzers auswerten:** `python3 -I tools/run-frames.py --play` (sichert die neueste Nicht-Bench-
  Sitzung nach `~/.local/share/leonuesen/play-logs/`, der Launcher behält nur 15 Master-Logs) liefert Einstellungen,
  Median/Tiefs der 5-s-Fenster, Ruckler je Minute mit Uhrzeit, schlimmste Bilder (mit Textur-/Kopier-/Warteanteil),
  ERROR-Zeilen. Der Besitzer nennt Uhrzeiten auffälliger Stellen → Zeitleiste vergleichen. VOR jedem Bench-Lauf
  zuerst sichern.
- **Kartenprofile (Besitzer 07.12.: „9070 nach wie vor eigenes Profil, Grafikprofil für die 6600 XT“, Stabilität und
  Bild vor allem):** `card_defaults` im Launcher füllt, was das Startfenster leer lässt: RDNA4 Series X/Original/FSR 4 +
  ML-Frame-Gen (`LEONUESEN_FRAMEGEN=1`), kein Lossless; RDNA2 (6600 XT) Series S, Lossless ×2, AMD-Frame-Gen aus. Ein
  Kartenwechsel leert Lossless und Frame-Gen wieder (`card_changed`); ein ausdrückliches Lossless 0 bleibt 0. Leistungs-
  schalter werden erst nach Bildkontrolle zum Standard und dann nur im Profil der Karte, für die sie gemessen sind.
- **M6 9070 blind vorbereiten** (noch nicht bestellt): Series-X/RDNA4-Profil darf durch keine Änderung brechen;
  Launcher-Tests decken die Kartenwahl ab; Schalter für die 6600 XT greifen nur dort.
- **Bildkontrolle**: jede übernommene Änderung mit Screenshot aus dem Bench (gleiche Stelle) gegen die Basis.

## Plan und Kandidaten
- Nach Rückmeldung zu test.7: Heck-Artefakte mit dem Programm-Log bestätigen; ggf. F1-Preset-Vorrang ändern.
- xmem-PRs noch zu prüfen: #665 (Ambient-Bereitschaft, Textur-Übergabe; groß, 3.200 Zeilen), #623, #597, #626
  (Korrektheit/Ruckler), #637/#638/#642/#643/#677 (CPU), #602/#634 (Hardware-RT, für die 9070), #681
  (Benchmark-Steuerung), #684 (Direct-FG mit HDR10).
- **9070**: vorbereitet (test.5): Karte wird erkannt, Einstellungen der 6600 XT werden verworfen, Auto wählt
  Series X + Original + FSR 4 + ML-Frame-Gen. Erster Start baut die Pipelines neu (neuer Treiber/Karte). Danach
  RT-Schalter testen, SandBars RT-Trims und xmem #602/#634 ansehen. PCIe x16 statt x8 sollte unserem Engpass helfen.
