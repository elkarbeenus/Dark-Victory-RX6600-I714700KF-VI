# Leonuesen-Linie `larp`: Übergabe

Stand 09.12.2026 (test.9). Dieser Zweig ist die neue Hauptlinie des Besitzers. Er wurde am 08.12. entschieden, nach dem Vergleich unten.

## Handheld (Zweig `handheld`, ab 09.12.2026)

- `handheld` ist am 09.12. 1:1 aus `larp` test.9 (`52d05f1`) entstanden. Ziel ist die Legion Go S mit 16 GB.
  - Release: `leonuesen-handheld-city`.
  - Dateien: `Leonuesen-handheld-x86_64.AppImage` und `Leonuesen-handheld-city.zip`.
  - Gebaut wird durch einen Tag `leonuesen-handheld-<name>`.
  - Wo Tags nicht gepusht werden dürfen (Cloud-Sitzung, HTTP 403), geht es über einen Branch `handheld-release/leonuesen-handheld-<name>`. Der Workflow legt den Tag dann selbst auf diesen Commit, wie früher bei `xmem-release/`.
  - Ein erneuter Push ersetzt das Release, beim Branch wandert auch der Tag mit.
- Gerät: Ryzen Z2 Go (4 Kerne Zen 3+, 8 Threads), Radeon 680M mit 12 RDNA-2-CUs, 16 GB LPDDR5X-6400 für alles, 8" mit 1920×1200 und 48–120 Hz VRR.
  - Grob ein Drittel der Rechenleistung der 6600 XT, ohne Infinity Cache und mit etwa 100 statt 256 GB/s.
  - Die 16 GB teilen sich SteamOS, das Spiel und die Grafik. Der feste Grafikteil (BIOS „UMA Frame Buffer Size“, Auto/4G/6G/8G) fehlt in `MemTotal`.
- Erwartung, nicht gemessen: 12–18 fps Basis mit unserem Profil. Erstes Ziel ist ein sicherer Start, der die 16 GB nicht sprengt, mit ruhiger 30er-Grenze.
- Geändert sind nur der Launcher und die Profile. `larp.exe` und die Ersatz-Shader sind dieselben wie bei test.9, der Shader-Cache bleibt also gültig.

### Profil `legiongos` (`leonuesen/appimage/profiles/legiongos.env` und `.ini`)

- Series S, `--stream-budget 2000` und kein Kartenbudget.
  - Auf geteiltem Speicher ist die „Karte“ nur der BIOS-Anteil, der Rest läuft in denselben RAM.
  - larps automatisches Budget wäre ein Drittel des BIOS-Anteils, also 0,7–2,7 GB je nach Einstellung.
- Ausgabe 1280×720 (`resolution`), das kleinste Format, das das Spiel kennt. Das Display bzw. gamescope skaliert hoch, mit schmalen Balken oben und unten (16:9 auf 16:10).
- Renderstufe FSR balanced (etwa 736×416) und Schärfe 0.3.
- Grenze 30, auch mit Frame Generation (FSR-FG zeigt dann bis 60).
- `texture_detail = 1`: gestreamte Texturen eine Stufe gröber, etwa ¾ weniger Speicher für die nächsten Texturen.
- Die Schlüssel des 6600-XT-Profils plus `volumetrics_quality`, `global_illumination_quality` und `water_quality` auf low. Auf der 6600 XT lag das im Rauschen, auf 12 CUs zählt die Pixelarbeit mehr.
- `object_detail_distance = 0.75`: weniger Objekte in der Ferne, also weniger Draws und weniger Speicher. Das gilt seit v1.3.0 (#1937).
  - Auf dem PC wollte der Besitzer keine Bildverluste, auf 8" sollte es kaum auffallen.
  - Zurück geht es mit `object_detail_distance = default` in `~/.config/leonuesen/larp-settings.ini`.
- Umgebung:
  - `LARP_UMA=1`: larp erkennt geteilten Speicher sonst nur bei höchstens 4 GB BIOS-Anteil.
  - 4 DirectStorage-Threads statt 10 (larps eigene Grenze auf UMA).
  - 32 GB DirectStorage-Speicher auf der Platte statt 64.
  - Lossless im Performance-Modus mit flow 0.5.
- Compile-Threads: larp nimmt auf UMA von sich aus nur 2 (ein Viertel der 8 Threads), jeder Thread kostet etwa 0,5 GB. Der erste Start dauert deshalb deutlich länger als die ~5 min auf dem PC.

### Launcher (`AppRun`), neu ab dieser Linie

- Auto-Profil, in dieser Reihenfolge:
  1. `legiongos`, wenn DMI eine Legion Go S meldet (`LENOVO` mit 83L3/83N6/83Q2/83Q3 oder „Legion Go S …“) oder die Karte eine AMD-APU ist (680M, 780M/740M, 890M, 8060S, Steam Deck).
  2. Sonst `9070` ab 12 GB auf der Karte.
  3. Sonst `6600xt`.
  - Vorher wäre die Go S als „6600 XT“ mit 7-GB-Kartenbudget gestartet.
- Menü:
  - Kopfzeile mit Gerät, geteiltem Speicher, BIOS-Anteil und Swap.
  - Warnung unter 8 GB Swap, die auch in `logs/starts.log` steht.
  - Neue Wahl „Renderstufe“ (`UPSCALE=auto|quality|balanced|performance` in `larp.conf`). auto heißt der Wert des Profils.
- Profile können neu setzen:
  - `DS_WORKERS` und `DS_CACHE_GB` für DirectStorage.
  - `PROFILE_ENV="KEY=wert …"`. Die Umgebung gewinnt.
- Profilwechsel: Ein Schlüssel, den das letzte Profil geschrieben hat und das neue nicht schreibt, geht einmal auf `default` (`profile-keys.list` neben `user-keys.list`). Ein Wechsel `legiongos` → `6600xt` behält also nicht 1280×720.
- Der CI-Check spielt eine Go S, ein Steam Deck und den PC mit gefälschtem `/sys` und `/proc` durch (`LEONUESEN_DMI_DIR`, `LEONUESEN_DRM_DIR`, `LEONUESEN_MEMINFO`).

### Einrichten auf der Go S

1. In Steam „Proton Experimental“ installieren. `Leonuesen-handheld-x86_64.AppImage` ausführbar machen und neben `files/` legen. Alternativ den Spielordner im Menü wählen.
2. Das AppImage als Nicht-Steam-Spiel hinzufügen und im Spielmodus starten. Das Menü geht per Touchscreen, mit `--no-menu` in den Startoptionen startet es direkt.
3. Swap: mindestens 8 GB, besser 16 GB. Die Kopfzeile im Menü zeigt den aktuellen Wert. Zuerst mit `swapon --show` prüfen, dass die Swap-Datei `/home/swapfile` ist. Dann im Desktop-Modus (Konsole, braucht ein sudo-Passwort):
   `sudo swapoff /home/swapfile && sudo dd if=/dev/zero of=/home/swapfile bs=1M count=16384 status=progress && sudo chmod 600 /home/swapfile && sudo mkswap /home/swapfile && sudo swapon /home/swapfile`
   Alternativ geht es mit CryoUtilities.
4. BIOS „UMA Frame Buffer Size“: Auto lassen, zum Vergleich 4G. 6G und 8G nehmen dem Spiel RAM weg. Das Profil erzwingt den UMA-Modus in jedem Fall.
5. Zum Testen am Netzteil spielen, im Steam-Schnellmenü unter Leistung die TDP-Grenze hoch bzw. aus. Den ersten Start (Shader und Pipelines) einmal am Netzteil durchlaufen lassen.
6. Messen: F9 zeigt die Leistungsanzeige. `~/.local/share/leonuesen/larp/home/play.log` hat jede Minute eine Session-Watch-Zeile (fps, Speicher je Pool), `logs/starts.log` jeden Start. `--bench` braucht xdotool und spectacle, geht also nur im Desktop-Modus.

### Offen (Handheld)

1. Erster Start auf der Go S messen: Zeit bis ins Spiel, Basis-fps, Speicher laut Session Watch, Swap-Nutzung, Abstürze.
2. Dann vergleichen:
   - Renderstufe performance gegen balanced.
   - FSR-FG, MVFG und Lossless x2 bei niedriger Basis.
   - `LARP_UMA_SINGLE_COPY=1` (larp, experimentell, spart gespiegelte Puffer).
3. Reicht der Speicher: `texture_detail = default` oder ein höheres Stream-Budget probieren.
4. Steam Deck mit demselben Profil probieren (schwächer: 8 CUs, 88 GB/s).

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
- Push nur auf `larp` (neu, 08.12. freigegeben), `handheld` (09.12. freigegeben), `xmem` und `6600xt`. Nie auf `main`. Backup: `git push -f https://github.com/elkarbeenus/test HEAD:larp`.
- Wenn der Besitzer nach dem Spielen „done“ schreibt: larp sofort beenden (`pkill -f 'Larp\\bin\\larp\.exe'`), bevor das Spiel neu speichert. Eigene larp-Läufe darf ich selbst beenden.
- Immer nur ein Spiel gleichzeitig. Keine Paketinstallation (umu, winetricks), kein sudo, nichts unter /sys schreiben.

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
     - #3169 (Kopien gepackt, 430 MB weniger auf der 6600 XT) ist unter Wine absichtlich aus, also nichts für uns.
   - Offene Perf-PRs (#3945 MVFG/Queues, #3906 Pacing-Jitter, #4042 ReBAR-Upload) erst nach dem Merge oben ansehen.
