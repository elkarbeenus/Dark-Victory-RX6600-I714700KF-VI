# Leonuesen-Linie `larp`: Übergabe

Stand 13.12.2026 (test.18). Dieser Zweig ist die neue Hauptlinie des Besitzers. Er wurde am 08.12. entschieden, nach dem Vergleich unten.

## Herkunft und Lizenz

- Basis ist [larpcity/larp](https://github.com/larpcity/larp), anfangs Tag `v1.2.6-linux-rc.2` (Commit `7531692`, am 08.12. getestet), mit voller Historie.
- Ab test.8 (09.12.): `release/linux-v1.3.0` (Commit `9583b79`, das stabile v1.3.0 für Linux) ist eingemischt. Der Workflow legt larp.exe ins offizielle Paket `larp-v1.3.0-linux-linux-FULL.zip`. Beim ersten Start werden die Shader einmal neu übersetzt, Pipelines nur für etwa 51 Programme.
- Lizenz: GPL-3.0 (`LICENSE`). Lizenz, Urheberangaben und Historie bleiben unverändert. Eigene Änderungen kommen als eigene Commits obendrauf.
- larps eigene Regeln stehen in `AGENTS.md`, z. B. keine Binärdateien, keine Spieldaten, keine geschützten Spieltitel in Commits. Sie gelten hier mit.
- **Keine PRs, Issues oder Kommentare bei larpcity/larp.** Das verbietet die Regel des Besitzers „keine PRs in fremde Repos“. Neue larp-Stände holen wir nur ab (`git fetch https://github.com/larpcity/larp …`).

## Warum larp (Messung 08.12., RX 6600 XT, 1080p-Ausgabe, Series S, unser Grafikprofil)

Dieselbe Szene: Autosave im Gefängnis, Zwischensequenz, Stand, 2–3 min.

| | Schnitt | Tiefstes | 1 %/10 %-Tief | Bild |
|---|---|---|---|---|
| larp, FSR Balanced (1120×624) | 35,7 fps | 27,6 | 10 %-Fenster 32,5 | sauber |
| larp, FSR Quality (1280×720) | 36,4 fps | 29,5 | 10 %-Fenster 31,2 | sauber |
| unser 6600xt-Build (xmem, 1280×720, ohne FG) | 25,9 fps | 12,9 | 1 % 10,3 | überbelichtet und weich, schwarze Flächen, 1.700–3.200 Draws pro Frame verworfen |

Gespielte Mission (Gefängnis und Flucht), larp mit unserem Profil: Schnitt 33,2 fps, 10 %-Fenster 26,4, nur 1 % der 5-s-Fenster unter 20 fps.
Mit den schweren Standard-Einstellungen des Spiels (RT-Schatten an, ohne larps Host-RT, weil `d3dcompiler_47` fehlt): 27,7 fps und Einbrüche auf ~12.

Die Renderauflösung ändert an larps fps kaum etwas (Balanced gegen Quality). In dieser Szene begrenzt also nicht die Pixelmenge.
larp belegt mehr Grafikspeicher (7,0–7,6 von 8 GB, wir ~5–6 GB). Das ist wahrscheinlich die Ursache für gelegentliches Textur-Flackern. `stream_budget = 3000` in `options.ini` hat daran messbar nichts geändert.

## Launcher-Fenster (ab test.12)

Siehe `leonuesen/launcher/README.md`. Es hat Reiter für Start, Grafik, Pfade, Spielstände (Sicherung,
Wiederherstellen, Übernehmen), Updates und Info und lässt sich mit dem Controller bedienen. `GUI=0` bringt das
kdialog-Menü zurück.

## Starten und Messen (`leonuesen/`)

- `start.sh` startet larp ohne umu und winetricks, nur mit Steam-Proton (Standard: Proton Experimental).
  - Paket: das Release-FULL-Zip nach `leonuesen/Larp/` entpacken (oder `LARP_DIR=…`).
  - Prefix: `~/.local/share/leonuesen/larp`. exFAT kann die Symlinks eines Prefix nicht halten.
  - Daten, Spielstände und Caches liegen in `leonuesen/home/` (nicht im Git).
  - 6600 XT: `./start.sh --console series-s`, 9070: `./start.sh`.
- `stand.sh <name> <sekunden> [larp-args]` misst ohne Hände: starten, Enter im Startbild, im Spiel messen, larp selbst beenden. Ergebnis: `<name>.txt`, `home/play-<name>.log`, Screenshot.
- `sum.sh [log]` gibt aus larps Log eine Zeile pro 5-s-Fenster aus: fps, Draws, Median, p95, p99, längster Frame.
- Unser Grafikprofil in larp: `settings.xml` aus `~/.local/share/leonuesen/data/7952987A/storage/settings/` nach `home/data/7952987A/storage/settings/` kopieren.
- Erster Start baut ~60.000 Pipelines (6600 XT: ~6 min), beim ersten Laden kommen ~20.000 dazu.
- F9 = Leistungsanzeige, F10 = larp-Menü.

## AppImage (`leonuesen/appimage/`, ab `larp-v1.2.6-test.5`)

- `Leonuesen-larp-x86_64.AppImage` neben den Ordner `files/` legen und starten. Ab test.9 ist das Menü (kdialog) ein Hauptmenü mit diesen Punkten:
  - Spiel starten.
  - Spielordner: Ordnerauswahl, gültig ist `files/` selbst oder der Ordner darüber. Liegt kein Spiel neben dem AppImage, kommt die Auswahl von allein, auch wenn das Menü aus ist. Der Pfad wird als `GAME` gespeichert.
  - Profil / Frame Generation / Bildrate:
    - Profil: Auto, 6600 XT oder 9070. Auto erkennt die AMD-Karte mit dem meisten Speicher, ab 12 GB gilt 9070.
    - Frame Generation: aus, Lossless x2/x3 (lsfg-vk mit `Lossless.dll` aus Steam), FSR-FG 2x oder MVFG 2x (larp).
    - Bildraten-Grenze: Auto heißt 30 mit Lossless auf der 6600 XT, 40 auf der 9070, sonst 60.
  - Bild-Extras (larp 1.3.1):
    - Vignette, Filmkorn und Linsenreflexe an/aus, Standard ist jeweils an (Spieloptik).
    - Sichtfeld Third Person zu Fuß und im Fahrzeug, Standard oder 80–120°.
    - Diese Werte landen in `larp-settings.ini`. Zurück auf Standard heißt, der Schlüssel fliegt raus und geht per Reset auf `default`.
    - Dazu der Heck-Zusatzdurchgang für FSR-FG: `VPASS=1` setzt `LARP_FG_VEHICLE_PASS=1`.
  - „Menü beim Start“ an/aus. Aus heißt, der Start geht danach direkt. Das Menü kommt mit `--menu` zurück.
- Gespeichert wird in `~/.config/leonuesen/larp.conf` (`PROFILE`, `FG`, `CAP`, `MENU`, `VPASS`, `GAME`, optional `PROTONPATH`, `HOME_DIR`, `CACHE_DIR`, `OVERLAY`).
- Daten: Prefix, Spielstände und Cache liegen unter `~/.local/share/leonuesen/larp/` (`prefix/`, `home/`, `logs/`). Jeder Start wird in `logs/starts.log` protokolliert.
- Profile stehen in `profiles/<name>.env` (Konsole, FSR-Stufe, Budgets, Grenzen) und `profiles/<name>.ini`.
  - Die `.ini`-Grafikschlüssel landen bei jedem Start in larps `settings.ini`.
  - Eigene Werte kommen aus `~/.config/leonuesen/larp-settings.ini` und gewinnen.
  - Ab test.7: Ein Schlüssel, den die eigene Datei nicht mehr setzt (und das Profil nicht setzt), geht beim nächsten Start auf `default` zurück. Die zuletzt gesetzten Schlüssel stehen in `~/.local/share/leonuesen/larp/user-keys.list`. Vorher blieben alte Testwerte stehen.
  - `LEONUESEN_LARP_ARGS="..."` ersetzt die larp-Argumente des Profils, für Tests wie ein anderes `--card-budget`.
  - 6600 XT: Series S, FSR balanced, `--card-budget 7000 --stream-budget 3200`, Bewegungsunschärfe, RT-Schatten und Partikelschatten aus, Spiegelungen und Reflexionen niedrig.
  - 9070: Series X, FSR quality, keine Bremse.
- `--bench <name> <sekunden>` misst ohne Hände (wie `stand.sh`). Ergebnis in `logs/<name>.txt`.
- Steam Controller: nur mit Dongle oder Kabel, nicht über Bluetooth allein (Test 08.12.).

## Messungen 08.12. abends (AppImage test.5, 6600 XT, Besitzer fährt, je 3 min, Basis-fps = Bilder des Spiels)

| Lauf | Basis Ø | Fenster < 20 | Fenster ≥ 28 | Eindruck des Besitzers |
|---|---|---|---|---|
| ohne FG | 26.8 | 0 | 13 | |
| Lossless x2, Qualität, flow 0.8 | 21.9 | 9 | 1 | bricht ein |
| Lossless x2, Performance, flow 0.5 | 26.3 | 1 | 14 | keine Artefakte |
| FSR-FG 2x | 27.3 | 0 | 13 | „echt porno“, am flüssigsten, aber das Heck schmiert |
| MVFG 2x | 28.5 | 0 | 11 | kein Schmieren, wirkt weniger flüssig |
| FSR-FG + small_cull 4, object_detail 0.5, local_shadow medium | 26.1 | 0 | 10 | gleiche fps je Draw-Bereich, bringt nichts |

- Die larp-Anzeige zählt nur die Bilder des Spiels. FSR-FG und MVFG schreiben „frame generation shown: N pictures/s“ ins Log (FSR-FG: 47–49 beim Fahren, nichts verworfen). Lossless zählt dort gar nicht mit.
- Die Einbrüche (20–24) liegen bei „the card about 99% busy“. Die 6600 XT ist durch GPU-Arbeit begrenzt, nicht durch die Zahl der Draws.
- Ein Absturz im Spielcode im Startbild (0xc0000005, `logs/play-c-crash.log`) in 13 Läufen, der Neustart lief.
- Entscheidung: FSR-FG wird Standard für die 6600 XT, MVFG und Lossless bleiben im Menü. Lossless nutzt auf der 6600 XT den Performance-Modus mit flow 0.5.

## Messungen 09.12. (test.6, 6600 XT, FSR-FG)

- Fahrt des Besitzers (3 min): Basis Ø 26.7, 52 Bilder/s angezeigt, 8 Hänger über 100 ms (am 08.12.: 27.4 und 5). Achtung: Die Testwerte small_cull 4, object_detail 0.5 und local_shadow medium waren noch aktiv (Fehler oben, behoben in test.7). Mehr dichte Stellen als am 08.12.
- Karte: 7.7 von 8.1 GB belegt, 0.8–1.0 GB liegen im RAM.
- Stand, je 2–2.5 min, mit `--bench`. Verglichen wird die Bildzeit bei gleicher Draw-Zahl (lineare Anpassung), weil der Stand je nach Verkehr schwankt. Zwei Läufe ohne Änderung lagen 1–2 ms auseinander.

| Änderung | ms bei 6000 Draws | Ergebnis |
|---|---|---|
| ohne Änderung (4 Läufe) | 32.1–33.3 | Rauschen 1–2 ms |
| directional_shadow_quality medium | — | Das Spiel nutzt schon medium, also keine Änderung |
| volumetrics_quality low, global_illumination_quality low (einzeln und zusammen) | im Rauschen | kein Gewinn |
| `--card-budget` 6500 / 6000 | 32.5 / 33.3 | belegt nur 0.1–0.2 GB weniger, kein Gewinn |
| FSR performance statt balanced (960x544 statt 1120x624) | 31.9 | etwa 1 ms, kaum etwas für 25 % weniger Pixel |

- Folgerung: Die 6600 XT hängt an Arbeit, die nicht von der Auflösung abhängt und mit der Zahl der Draws wächst (etwa 2–3 ms je 1000 Draws). Die Grafikschlüssel des Spiels bringen dagegen nichts Messbares. Weiter kommt man nur mit einem GPU-Profil (welche Pässe kosten?) oder mit der 9070.

## Regeln (Besitzer)

- Antworten an den Besitzer auf Deutsch, kurz und locker.
- Push nur auf `larp` (neu, 08.12. freigegeben), `xmem` und `6600xt`. Nie auf `main`. Backup: `git push -f https://github.com/elkarbeenus/test HEAD:larp`.
- Wenn der Besitzer nach dem Spielen „done“ schreibt: larp sofort beenden (`pkill -f 'Larp\\bin\\larp\.exe'`), bevor das Spiel neu speichert. Eigene larp-Läufe darf ich selbst beenden.
- Immer nur ein Spiel gleichzeitig. Keine Paketinstallation (umu, winetricks), kein sudo, nichts unter /sys schreiben.
- Seit 17.12. gilt: nur noch optimieren, und zwar in diesem Repo.
  - Nicht mehr eigenständig fremde Repos (larpcity, VODKA, vodka-rdna …) nach Übernehmbarem durchsuchen.
  - Nichts im Netz suchen, was der Besitzer nicht ausdrücklich sagt.

## Offen

1. Prüfen: Jeder Push auf `larp` startet den Job `check` (Sekunden). Er prüft `bash -n`, x-Bits im Git (exFAT speichert keine, also `git update-index --chmod=+x`), YAML, einen Probelauf des Launchers je Profil und FG und den AppDir-Bau. Gebaut wird nur bei einem Tag.
   Bauen und Veröffentlichen: Ein Tag `larp-v<version>-test.<n>` pushen (`git tag larp-v1.2.6-test.N && git push origin larp-v1.2.6-test.N`). Dann baut `.github/workflows/leonuesen-larp.yml` auf `windows-latest` `larp.exe` und die Ersatz-Shader. Er legt sie ins offizielle FULL-Paket (`v1.2.6-linux-rc.2`, sha256-geprüft), zusammen mit `leonuesen/`, und veröffentlicht `Leonuesen-larp-<tag>.zip` als Pre-Release. `workflow_dispatch` geht nicht, weil die Datei dafür auf `main` liegen müsste.
2. AppImage gebaut (siehe oben). Die Lossless-x2-Messung mit und ohne Grenze 30 steht noch aus.
3. 6600 XT: Die Grafikschlüssel sind am 09.12. getestet, siehe Messungen oben. Keiner bringt etwas, auch Budget und Auflösung kaum. Offen sind noch bvh_quality bzw. larps Host-RT und water_quality, danach ein GPU-Profil, etwa mit `RADV_THREAD_TRACE` oder RGP, falls erlaubt. Ob das Heck mit test.6 noch schmiert, muss der Besitzer sagen.
4. RX 9070: dasselbe Paket mit `./start.sh` (Series X) testen.
5. Neue larp-Stände regelmäßig ansehen und gezielt übernehmen. Stand 08.12. abends:
   - Kein neues Linux-Release nach `v1.2.6-linux-rc.2`.
   - **Übernommen in test.6 (08.12. abends):** PR #3968 + #3969 (FSR 3.1 FG ohne Schmieren am Auto und an seinem Schatten, Ränder ohne Streifen; `LARP_FG_CAR_FIX`, `LARP_FG_CAR_SHADOW`, `LARP_FG_EDGE_FIX`, alle an) und main 447b9cb (#3951, DirectStorage liest Archive auf SSDs etwa 4× schneller).
     - Konflikte gab es mit unserer Versionsfestlegung in `fsrfg.rs` (`LARP_FSR_FG_VERSION`) und mit `ShownMeter`/`CARD_KEPT` in `dlssfg.rs`. Beides ist zusammengeführt.
     - Im Log stehen „car fix: on“ und „AMD's passes swapped for ours“.
     - Stand mit FSR-FG: Basis Ø 32.7, 70 Bilder/s angezeigt, kein Absturz.
     - Offen: Der Besitzer fährt mit test.6 und prüft, ob das Heck noch schmiert.
   - **09.12., test.8:** v1.3.0 Linux eingemischt (Konflikt nur in `build.rs`, beide Teile behalten). Er bringt #1937: `lod_scale`/`object_detail_distance` gilt jetzt dauerhaft. Vorher setzte das Spiel den Wert beim Start auf 1.0 zurück, deshalb brachte unser Test mit 0.5 am 08.12. nichts. Der Besitzer will aber keine Bildverluste, die Sichtweite bleibt also auf default.
     - Der Heck-Fix ist auf den neuen Stapel getauscht: PR #4132 mit #4130, der neuen Fassung von #3969 und #3968. Unsere alten Picks wurden dafür durch die Upstream-Fassung ersetzt.
       - #4130 hält bei niedriger Basis-fps die Markierung des eigenen Autos zwischen echten Bildern, zieht keinen Strich mehr am unteren Rand und hält den Schatten ruhig.
       - #4132 ist ein eigener Durchgang über das erzeugte Bild am eigenen Auto, nur mit `LARP_FG_VEHICLE_PASS=1`.
       - In `fsrfg.rs` und `dlssfg.rs` gab es dieselben Konflikte wie in test.6, gelöst wie dort.
     - Mit test.6 hat das Heck beim Fahren laut Besitzer noch geschmiert (09.12.).
     - test.8, erster Start (09.12.): Shader übersetzt und Pipelines fertig in etwa 5 min (89 253 Pipelines). FSR-FG startet trotz „Windows 10“, im Log stehen „car fix: on“ und „vehicle pass: off“. Im Stand (andere Stelle als am Morgen): Basis Ø 30.5 bei 4840 Draws, 59 Bilder/s angezeigt, kein Absturz. Der Exit-Code 1 kommt vom Beenden durch die Bench.
     - Offen: Der Besitzer fährt mit test.8, einmal so und einmal mit `LARP_FG_VEHICLE_PASS=1`.
   - test.9 (09.12.): `v1.3.1-linux-rc.1` eingemischt (release/linux-v1.3.1 @ efd8157c), ohne Konflikt.
   - test.10 (10.12.): `v1.3.1-linux-rc.3` eingemischt (Tag, Commit `3a274a5`), ohne Konflikt; Basis-Paket
     `larp-v1.3.1-linux-rc.3-linux-FULL.zip` (SHA-256 wie auf der Release-Seite, `708469…c999`). Neu für uns: rc.2
     schaltet den Fix gegen den FPS-Einbruch auf Karten unter 10 GB standardmäßig ein; der gemeinsame Speicherpool der
     Render-Ziele behält deren Priorität und bekommt seine volle Seitenzahl (#4650, #4585); Wetter-Fix in F10 (aus);
     empfohlene Einstellungen (`larp recommend`); rc.3: Absturz beim Start auf den größten Karten, Commit-Zahlen im
     `play.log`. Cache laut Release ab rc.1: NONE (nichts neu übersetzt, Pipelines einmal neu aufgesetzt). Laut Release
     auf AMD weiter offen: schwarze Straßen und blockige Schatten (die Fixes zielen auf NVIDIA).
     Neues Profil `9060xt` (RX 9060 XT 16 GB, Navi 44 `0x7590`, Auto bei ≥ 12 GB): Series X, FSR Balanced, RT-Schatten
     aus – ein Startwert, noch nicht gemessen; der Besitzer bestellt nächste Woche eine 9060 XT 16 GB oder eine 9070.
     Eine 9060 XT mit 8 GB bekommt das 6600xt-Profil (Speicherbremse).
     Release aus der Cloud-Sitzung: Tags pushen lehnt deren Git-Proxy ab (HTTP 403); der Workflow läuft deshalb auch
     von Hand: `gh workflow run leonuesen-larp.yml --ref larp -f release_tag=larp-v<version>-test.<n>` (das Release legt
     den Tag auf den Commit). Vom eigenen PC geht weiter der Tag-Push.
     - Neu darin:
       - Tiled-Schatten-Fix für 32-Lane-Hosts (#432).
       - Schnellerer erster Start: Shader werden nicht mehr doppelt übersetzt (#4434).
       - Bild-Zeilen (Vignette, Filmkorn, Linsenreflexe, FOV, HDR).
       - Jede Minute eine Session-Watch-Zeile in play.log (fps, Warten auf die Karte, Speicher je Pool). Die Zeile hilft beim fps-Einbruch auf 8-GB-Karten (#3789), `LARP_SESSION_WATCH=0` schaltet sie ab.
     - Beim ersten Start wird einmal alles neu übersetzt.
     - Für die fps bringt 1.3.1 nichts. Der CFG-Pass #3758 ist erst auf main, mit voller Cache-Auswirkung, und macht die Shader nur 0,06 % kleiner.
     - Erster Start (09.12., 6600 XT, FSR-FG, Haus am Wasser):
       - Im Spiel nach 4:45 min.
       - Im Stand Basis 29.9 ms Median, 31.4 ms@6000 Draws (test.8 lag bei 31.0, also gleich), 61–66 Bilder/s angezeigt.
       - Kein Absturz, dieselben zwei Warnungen wie bei test.8 (SDL3, Overlay-Blend).
       - Session watch nach 5 min: 6.8 GB auf der Karte (Budget 7.3), 0.87 GB im PC-Speicher.
     - Fahrten des Besitzers (09.12. abends, 6600 XT, FSR-FG; Basis-ms aus linearer Anpassung über die Draws):
       - test.6 (Morgen, 3 min): 33.8 ms@6000 und 45.9 ms@10000 Draws, Median 52 Bilder/s angezeigt.
       - test.9 mit Heck-Fix (1.2 min): 36.5 und 51.1 ms, 53 Bilder/s. Fühlte sich „bisschen schlechter“ an.
       - test.9 mit `LARP_FG_CAR_FIX=0` (20 min): 37.6 und 51.1 ms, 54 Bilder/s. Bei Action bricht es stärker ein.
       - Ergebnis: Der Heck-Fix kostet nichts Messbares. Die ~10 % gegenüber test.6 kommen entweder von 1.3.x oder von anderen Strecken und Szenen. Ungeklärt, ein A/B von test.7 gegen test.9 an derselben Stelle fehlt noch.
       - Das Spiel läuft in einem Fenster mit 1823×990, die FG-Bilder werden also verkleinert. Ob das vor 1.3.0 auch so war, ist unbekannt (die Warnung gibt es erst seit 1.3.0).
     - #3169 (Kopien gepackt, 430 MB weniger auf der 6600 XT) ist unter Wine absichtlich aus, also nichts für uns.
   - test.11 (11.12.): `v1.3.1-linux-rc.4` eingemischt (Tag, Commit `8e011c6`), ohne Konflikt; Basis-Paket
     `larp-v1.3.1-linux-rc.4-linux-FULL.zip` (SHA-256 aus der Release-API, `563c92…b1ef`). Laut Release 167 PRs, 418 von
     1.110 Shader-Programmen neu übersetzt (erster Start dauert länger).
     - Neu für uns (unter Proton an): #4042 Upload-Puffer im ReBAR-Speicher (`GPU_UPLOAD`, solange im Budget),
       #5401 AMD-Root-Signaturen (Konstanten zuerst, `LARP_ROOT_CONSTANTS_FIRST=0` schaltet ab), #2335 RT-Zähler im
       VRAM, #4219, Shader-Optimierungen (#3436, #3883, #3758), F10-Fixes (Frame-Cap sofort, rechter Stick auf Tasten).
     - Nicht für uns: #3169 (Kopien packen) ist unter Wine weiter aus; `LARP_PACK_COPIES=1` erzwingt es (unter Proton
       ungemessen, 6600 XT: laut PR ~430 MB weniger VRAM). #4434 war schon in test.10.
     - Neu von uns: `RADV_DEBUG=bvh4` für RDNA 4 (larp-Doku #1761: Gerät nach Minuten mit RT verloren unter Mesa
       26.2.x, mit bvh4 bei gleicher fps stabil; Mesa 26.3 hat die Fixes). Profile 9060xt/9070: `RADV_BVH4=auto` = an
       bei RDNA-4-Karte, außer die Host-Mesa (`pacman -Q vulkan-radeon`, sonst `vulkaninfo`) ist ≥ 26.3. Schalter:
       `BVH4=auto|on|off` in `larp.conf`, `LEONUESEN_RADV_BVH4=0|1` übersteuert. `starts.log` zeigt `bvh4=… (mesa …)`.
   - test.12 (11.12.): **Launcher-Fenster** statt kdialog-Menü (Wunsch des Besitzers: „schöne GUI mit Reitern,
     Auto-Updates, Spielpfad, Savepfad zum Backuppen, QoL“). Code: `leonuesen/launcher/` (Rust, egui/eframe 0.38 mit
     glow, evdev für den Controller), Beschreibung in `leonuesen/launcher/README.md`.
     - AppRun startet das Fenster mit den `LEONUESEN_*`-Werten. Das Fenster schreibt nur `larp.conf` und
       `larp-settings.ini`. Exit 0 = spielen (AppRun liest neu), 3 = beenden, sonst kdialog-Menü als Rückfall.
       Abschalten: `GUI=0` in `larp.conf` oder `LEONUESEN_GUI=0`.
     - Neu in AppRun (je mit Schalter):
       - Sicherung von `saves/`+`storage/` vor jedem Start nach `BACKUP_DIR` (Standard
         `~/.local/share/leonuesen/larp/backups`, Name `saves-<Zeit>-auto.tar.gz`). An mit `BACKUP_ON_START=1`, es
         bleiben die neuesten `BACKUP_KEEP=10`; `LEONUESEN_BACKUP=0|1` übersteuert.
       - `PACK=1` → `LARP_PACK_COPIES=1` (`LEONUESEN_PACK_COPIES`), ungemessen.
       - `starts.log` zeigt `pack=`.
     - Updates: GitHub-API über `curl`. Installieren lädt neben das laufende AppImage, prüft die SHA-256 aus
       `.sha256`, behält das alte als `.old` und startet das neue mit `--menu`.
     - Geprüft in der Cloud-Sitzung (Xvfb, Mesa llvmpipe, xdotool):
       - Alle Reiter gerendert und als Screenshot angesehen.
       - Exit-Codes 0 (Enter auf „Spielen“, F5) und 3 („Beenden“); `PROFILE=9070` wird gespeichert.
       - Wiederherstellen über den Bestätigungsdialog: alte Stände vorher gesichert, Marker-Datei weg.
       - Tab-Reihenfolge Spielen → Beenden → Inhalt.
       - 13 Unit-Tests (Konfig, Sicherung/Wiederherstellen/Import ohne Mischen, Release-Auswahl, Stick).
       - CI-`check`: Fenster-Exit-Codes mit Ersatzprogramm, Sicherung + Aufräumen mit Ersatz-Proton.
     - Nicht geprüft: echter Controller, Steam-Spielmodus (gamescope), Update-Download (in der Sitzung blockt der
       Proxy `api.github.com` für `curl`), echtes Spiel.
   - test.13 (11.12.): Durchsicht von `skuza-oss/vodka` (VODKA v0.5.5).
     - Was VODKA ist: ein Windows-Fork von larp nur für NVIDIA (laut README keine AMD-Unterstützung). Für uns
       unbrauchbar: DLSS/Streamline/MFG-Unlocker, Reflex, XeSS, Windows-Threadprioritäten, Raw-Maus-Thread,
       WebView2-Launcher, ihr Async-Compute (eigene Fehler). Der Rauch-Fix (`narrow_guarded_selects`) betrifft nur
       ihren eigenen Optimierer.
     - Schon in rc.4: Warm-Manifest, Make-up-Fix, Wetter-Fix, `LARP_RESIDENCY_ALIAS_POOL`, `LARP_KEPT_MIPS_MB`.
     - Übernommen, direkt aus larp-Main (sauber cherry-picked, `-x`): #5488 (Shifts hält seine Ressource am Leben),
       #5522 (typisierte Buffer-Views 4 KiB Luft), #5504 (Heap-Pass erst nach Refresh veröffentlicht), #5490 (xasync
       hält Queue und Callback), #5602 (fence_wait_detour 25 ms statt 1 ms).
     - Übernommen von VODKA, nur als Schalter: larp #1816 (in larp nicht gemergt), ein Wasser-Ränder-Fix in
       `poolheap.rs::lay_out`. `LARP_ALIAS_OVERLAP_LIMIT=1` begrenzt die Host-Überlappung zweier Alias-Pool-Mitglieder
       auf ihre gemeinsamen Konsolen-Bytes. Standard aus (VODKA: an), weil es VRAM kosten kann. Wirkt nur auf Karten
       unter 10 GiB (nur dort gibt es den Pool).
     - Fenster und AppRun: `WATERFIX=0|1` und `KEPT_MIPS=<MiB>` (→ `LARP_KEPT_MIPS_MB`), `starts.log` zeigt
       `water=` und `mips=`.
     - Ideen für später: Spielsprache über `LC_ALL`/`LC_MESSAGES` für Proton. larp hängt
       `GetUserDefaultLocaleName` nicht ein, Wine liest die Locale. VODKA hat dafür `LARP_GAME_LANGUAGE`.
   - test.14 (11.12.): Fixes aus larp-Main nach rc.4, Stand der Spiegelung 11.12. 11:47 UTC. Neue Releases gibt es nur
     auf git.larpcity.xyz; dort ist rc.4 neu. git.larpcity.xyz blockt Bots und den Proxy der Sitzung, deshalb im
     Cloud-Browser angesehen. GitHub ist ein automatischer Spiegel.
     - Per Cherry-Pick (`-x`) übernommen:
       - Overlay: #3165 (F9 zeigt RAM), #2220 (VRAM-Ziel im F9, Konflikt in `locales/pt-BR.json` gelöst).
       - Speicher und Texturen: #4974, #1998, #4123.
       - #2004: RT-Meshlets prüfen, NaN-Ecken vor dem BLAS-Aufbau bereinigen.
       - Leistung: #5409, #2697 (Subrender ohne Sperren), #4448, #3091.
       - #3649: F10-Spielzeit (Konflikt in `docs/faq.md`, nur der eigene Absatz behalten).
       - #4620: Pool-Heap nach kurzem OOM nochmal versuchen.
     - Nicht übernommen: #2626 (F10-Controls nach Tastenänderung). Konflikt in `mouse.rs`/`extra.rs`, braucht andere
       Main-Änderungen; kommt mit rc.5.
     - Aus linux-test #1726: Bildschirm wach halten (`kde-inhibit` / `gnome-session-inhibit`, sonst `xset`, nicht
       unter gamescope). Code unverändert aus `linux/common.sh` in AppRun übernommen. Schalter `KEEP_AWAKE=1|0`
       (Standard an) bzw. `LARP_LINUX_INHIBIT_IDLE`, auch im Fenster unter Info. Lokal mit einem Ersatz-`kde-inhibit`
       geprüft: wird gestartet, endet mit dem Spiel, bei `KEEP_AWAKE=0` gar nicht.
   - Offene Perf-PRs (#3945 MVFG/Queues, #3906 Pacing-Jitter) erst nach dem Merge oben ansehen. #4042 ist seit test.11 drin.

## test.16 (11.12.2026): #5119, #3000 (`LARP_CARD_TIMES`) und das Profil `6600xt-low`

- Aufbau: test.14 (rc.4 und die GUI aus einem anderen Chat), dazu larpcity main #5119 (Puffer-Kopien in die Heaps der Schicht, plus ein `AtomicBool`-Import, der in der Pick-Basis fehlte) und #3000. #4448 und #4620 waren schon mit rc.4 drin. test.15 hat nicht gebaut, weil dieser Import fehlte.
- `6600xt-low` = 6600xt + `object_detail_distance 0.75` und `small_cull_threshold 2` (Titel: 1/1). Wird nur von Hand gewählt. Die anderen Profile setzen beide Schlüssel auf `default`.
- Messung im Stand (Haus am Wasser), je 150 s, in der Reihenfolge normal / low / normal:

| Lauf | Draws Median | Basis Median | ms@6000 Draws |
|---|---|---|---|
| normal a | 4566 | 29.0 ms | 33.1 |
| low | 7235 | 36.7 ms | 32.6 |
| normal b | 7384 | 33.3 ms | 31.4 |

- Ergebnis: Low senkt die Draws hier kaum (7235 gegen 7384), und die Bildzeit bei gleicher Draw-Zahl liegt im Rauschen. Im Stand bringt es keine messbaren fps. Die Draw-Zahl schwankt vor allem mit Verkehr und Szene, nicht mit der Detailweite. Ungeprüft ist noch die Stadtfahrt.

## test.17 (12.12.2026): Handheld-Profil `legiongos` in der larp-Linie, 9070 mit `LARP_ALIAS_SHARE=1`

- Auf der Legion Go S lief bisher das normale larp mit dem 6600-XT-Profil, und zwar mit ~12 fps.
  - `--card-budget 7000` übersteigt den 6-GB-BIOS-Anteil.
  - larp erkennt geteilten Speicher von selbst nur bis 4 GB Anteil.
- Die Erkennung kommt aus dem Zweig `handheld` (anderer Chat, unverändert gelassen): DMI 83L3/83N6/83Q2/83Q3 oder eine AMD-APU (680M, 780M/740M, 890M, 8060S, Steam Deck) → Auto-Profil `legiongos`.
  - Für die CI-Prüfung gibt es die Stellvertreter `LEONUESEN_DRM_DIR`, `LEONUESEN_DMI_DIR` und `LEONUESEN_MEMINFO`.
- Das Profil ist anders als im Handheld-Zweig. Laut Besitzer sah das Bild dort mit 720p, ~416p Renderauflösung und gröberen Texturen schlimm aus.
  - Ausgabe 1080p mit FSR Performance (960×540) und `upscaler_sharpening 0.3`.
  - Texturen und Detailweite wie im Spiel, dazu die Schlüssel des 6600-XT-Profils.
  - Series S, `--stream-budget 2000`, kein Kartenbudget, `LARP_UMA=1` (`PROFILE_ENV`), DirectStorage 4 Worker und 32 GB.
- Neue Profil-Schlüssel: `DS_WORKERS`, `DS_CACHE_GB` und `PROFILE_ENV`. `upscaler_sharpening = default` steht in den anderen `.ini`.
- In `starts.log` steht auf Handhelds eine Zeile mit `device=`, RAM, Swap und `uma=`, unter 8 GB Swap dazu eine Warnung.
- Auf dem Gerät noch nicht gemessen. Der Besitzer testet auf der Go S (BIOS UMA 6 GB).

## test.18 (13.12.2026): RT-Fixes aus larpcity main

- Aufbau: test.17 plus vier RT-Fixes aus larpcity main (GitHub-Spiegel vom 13.12. 04:09 UTC), vorgezogen für die
  RDNA-4-Karte vor rc.5. Auslöser: VODKA v0.7.0 (skuza-oss/vodka) hat sie auch. Dort sind AMD und Linux aber nur
  experimentell (Windows-AMD-Treiber; Linux nur Kommandozeile, Spielen mit Radeon ungetestet), daher kein Wechsel.
  - #5484: UAV-Barrieren auf Ziel-AS und Positions-Pool vor `rt::copied`. Konflikt gelöst: das Feld heißt bei uns
    `copies.pool`, in main `_pool`; beide Tests bleiben.
  - #5507: Raytracing-Schreibzugriffe über Queues hinweg in `Touch::meet` geordnet.
  - #5996: RTAS-Kopier-Barrieren unter Wine.
  - #6204: aktualisierbare AS bleiben ganz, die RT-Kopie ist geordnet.
  - Keine Shader-Änderung.
- Panne beim Release: Der Cloud-Chat wusste nichts von test.15–17 und hat per Dispatch `larp-v1.3.1-rc.4-test.15`
  angelegt. Sein Push war abgelehnt worden, darum wurde der Stand von test.17 (`6a39d679`) gebaut, ohne die RT-Fixes.
  Das Release kann gelöscht werden: Die Cloud-Sitzung darf Releases weder löschen noch ändern, und der Auto-Modus
  blockt das Löschen.
  - Lehre: vor dem Dispatch `git fetch` und prüfen, dass `origin/larp` der eigene Commit ist. Vor dem Nummerieren
    die Release-Liste ansehen.
  - 13.12.: Das falsche test.15-Release ist gelöscht. Der Tag `larp-v1.3.1-rc.4-test.15` bleibt auf `7b81bf16`, also dem
    ersten test.15, dessen Build am fehlenden `AtomicBool`-Import scheiterte. test.18 ist am PC installiert.
- Stand larpcity main: Die Linux-Arbeit zieht nach main (#6100, #6132). rc.5 wird erwartet, dann neu aufsetzen statt
  einzeln zu picken. Darin u. a. FSR-FG-Proxy-Swapchain (#3624), RDNA2-ISA-Fixes (#2095), abgesicherter Modus
  (#1879), GE-Proton-Erkennung (#6379).

## test.19 (14.12.2026): neu aufgesetzt auf larpcity v1.4-rc.1

- Basis: das offizielle `v1.4-rc.1` (`5bbbfdb6`, 14.12. 06:07 UTC, 513 Änderungen seit v1.3.1, Linux ganz in main).
  Paket `larp-v1.4-linux-rc.1-linux-FULL.zip`, sha256 `7807fa14…7998`, gleicher Aufbau wie rc.4.
- Alle 30 Picks der 1.3.1-Linie (#5488 … #6204) sind in v1.4 enthalten (per `cherry picked from` geprüft) und fallen weg.
- Mitgenommen:
  - PR #4132 (FSR-3.1-FG: Auto-, Schatten- und Rand-Fix, Fahrzeug-Pass), Head `eb8743e6` vom 14.12., per Merge.
    10 Konflikte mit v1.4 gelöst: Kontext-Erstellung behält die Versions-Rückfallebene von #5617 und tauscht unsere
    Pässe in jedem Versuch ein; Distortion-Feld, Auto- und Fahrzeug-Pass nur auf dem manuellen Weg (der AMD-Proxy
    #3624 ist nur nativ unter Windows und nie unter Wine an); der Schatten-Hinweis vor dem Zähler pro Liste.
  - Wasserkanten-Schalter `LARP_ALIAS_OVERLAP_LIMIT` (#1816), `poolheap.rs` ohne Konflikt.
  - `leonuesen/` (Launcher, AppImage, Profile inkl. legiongos), Workflow mit neuer Basis, README-Kopf, `.gitignore`.
- Nicht lokal kompiliert (der `cc`-Linker fehlt seit dem SteamOS-Update), nur in CI.
- Erster Start: v1.4 übersetzt alle 1.110 Shader neu (einmal langsam).
- Neu in v1.4 für uns: Fix für Ruckler über 1 s auf 8-GB-Karten (#6659), Wine-Speicher-Race (#6090), Partikel-Flackern
  auf 32er-Wellen (#6131), Streaming-Budget in Ladepausen (#2203), Pipelines vom Weltladen behalten (#6458),
  Proton-Auswahl ohne vkd3d mit Shader-Fehler (#6412; unser Experimental hat vkd3d `91320c71` vom 07.12., passt).
- VODKA v0.7.2 hat jetzt ein Linux-Paket (Tk-Launcher, braucht umu-run). Zum Vergleich liegt es unter
  `vodka/v0.7.2/` im Projektordner, gestartet mit `vodka/start-vodka.sh` (Proton Experimental direkt, eigener Prefix
  und Daten unter `~/.local/share/leonuesen/vodka`, Kopie der Spielstände). Keine Code-Übernahme.

## test.20 (14.12.2026): Profil 9070-s (RX 9070, Series S), von Hand wählbar

- Wunsch des Besitzers: Die 9070 startet automatisch mit Series X (Profil `9070`), daneben gibt es eine wählbare
  Series-S-Variante für mehr fps. Die Wahl bleibt in `larp.conf` (`PROFILE=9070-s`) und gilt beim Start.
- `9070-s` ist `9070` mit `CONSOLE=series-s`: FSR Qualität, alle Effekte, Speicher-Teilen, kein Kartenbudget
  (anders als `6600xt`, das auf der 9070 den Speicher auf 7 GB deckeln würde).
- Eingetragen im Launcher (Grafik → Profil, "9070 Series S" mit Hilfetext), im kdialog-Menü, in der Fehlermeldung
  und in der CI-Schleife. Headless-Trockenlauf: `--console series-s`, `alias=1`, `scale=quality`.
- Schätzung Stadt (Log 12.12.: 6600 XT 98 % ausgelastet, ~24 fps bei ~8.300 Draws): 9070 Series X ~35–45 fps nativ,
  9070-s ~50–60. Noch nicht gemessen, die Karte kommt ~15.12. (RX 9070 ohne XT, XFX Swift).

## test.21 (16.12.2026): Deferred Lists aus VODKA, kein Abgesicherter Modus, eigene Build-Basis

- RX 9070 seit 16.12. drin. Messung: Stadt Series X nativ 23–29 fps bei 5–11k Draws, 4K und 1080p gleich, das Spiel wartet
  0,0 ms auf die GPU. Gebremst haben die Render-Threads des Spiels, die jeden Zeichenbefehl selbst übersetzen
  (~2,4 ms je 1.000 Draws, wie auf der 6600 XT). Series S + FSR-FG am Startpunkt: 40 nativ, 80 gezeigt.
- Deferred Lists (`LARP_DEFER_LISTS`, VODKA a6ec2224 / larp #3863) auf v1.4 portiert: Die Aufrufe werden nur aufgeschrieben
  und von bis zu 8 eigenen Threads übersetzt. Konflikte in list.rs gelöst (v1.4s Listen-Splitting, PIX-Stack, mark_title
  bleiben); VODKAs AVX2-safecopy und 250-µs-Spin weggelassen. Launcher: `DEFER=1|auto|0` in larp.conf, Standard 1.
- `LARP_SAFE_MODE=0` als Standard: v1.4 startete nach jedem harten Beenden (Bench, pkill) still im Abgesicherten Modus
  (FG aus, Fenster, leerer Pipeline-Cache). Die erste 9070-Fahrt des Besitzers lief so.
- larpcity/larp ist seit 16.12. gesperrt (DMCA, HTTP 451). Die CI holt die v1.4-rc.1-Basis jetzt aus unserem test.20-Zip.

## test.22 (16.12.2026): Deferred Lists halten ihre Objekte fest

- test.21 mit `DEFER=1`: Karte öffnen (M) → GPU-Page-Fault (SQC data), device removed 0x887A0005, in Series X und S;
  mit `DEFER=0` kein Absturz (automatischer M-Test, beides nachgestellt). Beim Besitzer bis zum Fix `DEFER=0`.
- Fix aus VODKA 9ce1d88 (nur der thin.rs-Teil): jedes COM-Objekt, das ein aufgeschriebener Aufruf nennt (Pipeline,
  Ressource, Heap, Barrieren, Kopien), bekommt ein AddRef, bis die Aufnahme übersetzt ist; das Spiel kann es vorher
  nicht mehr freigeben. Konflikt in `Recording::run` von Hand gelöst (Freigabe beim CLOSE).

## test.23 (16.12.2026): Upscaler-Dispatch trifft mit Deferred Lists den richtigen Zustand

- test.21 = **STABLE** (Ordner `STABLE-test21/`, Release-Titel "(STABLE)"): DEFER=0, PACK=0.
- DEFER=1 stürzte nicht nur bei M ab, sondern zufällig an schweren Stellen (auch ~13 s nach dem Laden ohne Eingabe),
  test.21 wie test.22, PACK an wie aus.
- Ursache (Portierungsfehler): `with_state_raw` (v1.4, VODKA hat es nicht) nahm die Host-Liste über `host_list`
  (→ `thin::for_external`, die Liste von uns), den `State` aber von der Titel-Liste. FSR/DLSS (`with_state` von
  außen) meldeten `after_foreign` also dem falschen Zustand; die übersetzte Liste zeichnete danach mit den Heaps
  und Root-Signaturen des Upscalers weiter → GPU-Page-Fault. Jetzt wird zuerst gemappt, Liste und Zustand kommen
  aus derselben Liste (wie VODKAs `with_state`).

## Offen ab 17.12.2026: Heck schmiert, Schatten zittern (9070, FG)

- Meldung des Besitzers: mit FG ~40 fps, Stadt 25–30. Beim schnellen Fahren schmiert das Heck, und die Schatten zittern.
- Ideen und Testplan (erst Schalter, kein Build): `leonuesen/IDEEN-FG-Heck-Schatten.md`. Ergebnisse dort eintragen.

## test.24 (17.12.2026): Lossless auf der 9070 ohne 40er-Grenze

- Besitzer: mit Lossless x2 schmiert das Heck nicht und die Autoschatten flackern nicht (anders als FSR FG); Wunsch: ungelockt.
- 9070 / 9070-s: `CAP_FG=60` (vorher 40, von der 6600 XT übernommen) und `LSFG_FLOW=1.0` (vorher 0.8): besseres Bild,
  die Karte hat Luft (CPU-gebunden). x3 bei 60 braucht 180 Hz für vsync-Pacing.
- "Ungelockt" gibt es im Spiel nicht: die Bildraten-Einstellung kennt 15–60; ohne Vorgabe läuft es mit den 30 der Konsole
  (Log: "frame_rate 60 (the title's 30)"). `CAP=off` ("Keine") ergab deshalb 30; jetzt 60, das Maximum.

## test.25 (17.12.2026): Übersetzer der Deferred Lists auf VODKA-Stand (vodka-rdna main)

- `crates/larp-gpu/src/list/thin.rs` = vodka-rdna main (VGLALALA/vodka-rdna, GPL-3.0; skuza-oss VODKA Waves 1–8 und
  v1.4.1-pre.3): TLS-Wortpuffer, Wecken nur bei Wartenden, ein Lock pro Chunk, Batch-Stealing in `submitted`,
  Übersetzer-Priorität nach Bedarf (`LARP_THIN_PRIORITY`, Standard demand), COM-Pinning wie test.22.
- Angepasst: `back_list` wie bisher (alle Host-Listen hier sind direct, keine Typprüfung nötig), Throttling-Helfer lokal,
  Hitch-Zähler von VODKA weggelassen. `translators_awaited` exportiert (VODKAs dstorage-Yield ist aus, nicht portiert).
- Lokale Prüfung: `leonuesen-xmem/tools/cc-shim/check.sh larp-gpu` (ohne C-Compiler, ~20 s).
