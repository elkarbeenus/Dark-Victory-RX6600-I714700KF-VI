# Leonuesen-Linie `larp`: Übergabe

Stand 08.12.2026. Dieser Zweig ist die neue Hauptlinie des Besitzers. Er wurde am 08.12. entschieden, nach dem Vergleich unten.

## Herkunft und Lizenz

- Basis ist [larpcity/larp](https://github.com/larpcity/larp), Tag `v1.2.6-linux-rc.2` (Commit `7531692`), mit voller Historie. Genau dieser Stand wurde am 08.12. getestet.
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

- `Leonuesen-larp-x86_64.AppImage` neben den Ordner `files/` legen und starten. Ein Menü (kdialog) fragt nach:
  - Profil: Auto, 6600 XT oder 9070. Auto erkennt die AMD-Karte mit dem meisten Speicher, ab 12 GB gilt 9070.
  - Frame Generation: aus, Lossless x2/x3 (lsfg-vk mit `Lossless.dll` aus Steam) oder FSR-FG 2x (larp).
  - Bildraten-Grenze: Auto heißt 30 mit Lossless auf der 6600 XT, 40 auf der 9070, sonst 60.
  - „Wieder fragen?“: Wer Nein wählt, startet danach direkt. Das Menü kommt mit `--menu` zurück.
- Gespeichert wird in `~/.config/leonuesen/larp.conf` (`PROFILE`, `FG`, `CAP`, `MENU`, optional `GAME`, `PROTONPATH`, `HOME_DIR`, `CACHE_DIR`, `OVERLAY`).
- Daten: Prefix, Spielstände und Cache liegen unter `~/.local/share/leonuesen/larp/` (`prefix/`, `home/`, `logs/`). Jeder Start wird in `logs/starts.log` protokolliert.
- Profile stehen in `profiles/<name>.env` (Konsole, FSR-Stufe, Budgets, Grenzen) und `profiles/<name>.ini`.
  - Die `.ini`-Grafikschlüssel landen bei jedem Start in larps `settings.ini`.
  - Eigene Werte kommen aus `~/.config/leonuesen/larp-settings.ini` und gewinnen.
  - 6600 XT: Series S, FSR balanced, `--card-budget 7000 --stream-budget 3200`, Bewegungsunschärfe, RT-Schatten und Partikelschatten aus, Spiegelungen und Reflexionen niedrig.
  - 9070: Series X, FSR quality, keine Bremse.
- `--bench <name> <sekunden>` misst ohne Hände (wie `stand.sh`). Ergebnis in `logs/<name>.txt`.
- Steam Controller: nur mit Dongle oder Kabel, nicht über Bluetooth allein (Test 08.12.).

## Regeln (Besitzer)

- Antworten an den Besitzer auf Deutsch, kurz und locker.
- Push nur auf `larp` (neu, 08.12. freigegeben), `xmem` und `6600xt`. Nie auf `main`. Backup: `git push -f https://github.com/elkarbeenus/test HEAD:larp`.
- Wenn der Besitzer nach dem Spielen „done“ schreibt: larp sofort beenden (`pkill -f 'Larp\\bin\\larp\.exe'`), bevor das Spiel neu speichert. Eigene larp-Läufe darf ich selbst beenden.
- Immer nur ein Spiel gleichzeitig. Keine Paketinstallation (umu, winetricks), kein sudo, nichts unter /sys schreiben.

## Offen

1. Prüfen: Jeder Push auf `larp` startet den Job `check` (Sekunden). Er prüft `bash -n`, x-Bits im Git (exFAT speichert keine, also `git update-index --chmod=+x`), YAML, einen Probelauf des Launchers je Profil und FG und den AppDir-Bau. Gebaut wird nur bei einem Tag.
   Bauen und Veröffentlichen: Ein Tag `larp-v<version>-test.<n>` pushen (`git tag larp-v1.2.6-test.N && git push origin larp-v1.2.6-test.N`). Dann baut `.github/workflows/leonuesen-larp.yml` auf `windows-latest` `larp.exe` und die Ersatz-Shader. Er legt sie ins offizielle FULL-Paket (`v1.2.6-linux-rc.2`, sha256-geprüft), zusammen mit `leonuesen/`, und veröffentlicht `Leonuesen-larp-<tag>.zip` als Pre-Release. `workflow_dispatch` geht nicht, weil die Datei dafür auf `main` liegen müsste.
2. AppImage gebaut (siehe oben). Die Lossless-x2-Messung mit und ohne Grenze 30 steht noch aus.
3. 6600 XT: Grafikspeicher (larp ~7,5 GB) und Laufen mit Kamera (1 %-Tief) gezielt angehen.
4. RX 9070: dasselbe Paket mit `./start.sh` (Series X) testen.
5. Neue larp-Stände regelmäßig ansehen und gezielt übernehmen.
