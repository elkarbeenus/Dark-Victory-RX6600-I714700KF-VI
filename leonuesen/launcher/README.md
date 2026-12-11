# Leonuesen larp: Launcher-Fenster

Das Fenster ersetzt seit test.12 das kdialog-Menü des AppImages. Es ist ein eigenes Programm in Rust mit egui.
Es schreibt nur die beiden Einstellungsdateien, die AppRun schon immer liest. Das Spiel startet weiterhin AppRun.

## Ablauf

1. AppRun erkennt Karte, Auto-Profil und Spielordner. Es startet `leonuesen-launcher` und übergibt die Werte als
   `LEONUESEN_*` in der Umgebung.
2. Das Fenster schreibt `~/.config/leonuesen/larp.conf` und `~/.config/leonuesen/larp-settings.ini`.
   Unbekannte Zeilen bleiben erhalten.
3. Exit-Code 0 heißt „Spielen“: AppRun liest die Dateien neu und startet. Exit-Code 3 heißt „Beenden“: AppRun endet
   ohne Start. Bei jedem anderen Code (kein Fenster möglich, Absturz) zeigt AppRun das alte kdialog-Menü.

Das Fenster kommt nur, wenn ein Bildschirm da ist und `MENU=1` (Standard), `--menu` oder kein Spiel gefunden.
`GUI=0` in `larp.conf` oder `LEONUESEN_GUI=0` schaltet es ab, dann kommt wieder das kdialog-Menü.

## Reiter

- **Start**: Spiel, Proton, Profil und Spielstand-Sicherung auf einen Blick, Frame Generation und Bildraten-Grenze
  als Schnellwahl, ein Hinweis bei neuer Version.
- **Grafik**:
  - Profil, Frame Generation, Bildraten-Grenze, F9-Anzeige.
  - Bild-Extras: Vignette, Filmkorn, Linsenreflexe, Sichtfeld.
  - Experimentell: Heck-Zusatz (`VPASS`), RDNA-4-Schutz bvh4 (`BVH4`), Kopien bündeln (`PACK`), Wasser-Ränder-Fix
    (`WATERFIX` → `LARP_ALIAS_OVERLAP_LIMIT=1`, ab test.13).
  - Textur-Cache (`KEPT_MIPS` → `LARP_KEPT_MIPS_MB`, ab test.13).
- **Pfade**:
  - Spielordner (Feld oder kdialog-Ordnerdialog).
  - Proton: Steam-Versionen und `compatibilitytools.d`, z. B. GE.
  - Datenordner (`HOME_DIR`) und Cache-Ordner (`CACHE_DIR`).
- **Spielstände**:
  - Ordner der Spielstände.
  - Sicherungsordner (`BACKUP_DIR`), Sicherung vor jedem Start (`BACKUP_ON_START`, behält `BACKUP_KEEP`).
  - Sichern von Hand, Liste mit Wiederherstellen und Löschen.
  - Übernehmen aus einem anderen Ordner. Nach larps Regel werden `saves/` und `storage/` komplett ersetzt, nicht
    gemischt; vorher wird immer gesichert.
- **Updates**:
  - Fragt die Releases dieses Repos ab (`larp-v…`, per `curl`), beim Öffnen nur mit `UPDATE_CHECK=1`.
  - Installieren lädt das AppImage neben das laufende und prüft die SHA-256-Summe. Das alte bleibt als `.old`
    liegen, danach startet das Fenster die neue Version.
- **Info**:
  - System, Bildschirm wach halten (`KEEP_AWAKE` → `LARP_LINUX_INHIBIT_IDLE`, ab test.14), Fenster beim Start an/aus
    (`MENU`), Größe der Oberfläche (`GUI_SCALE`).
  - Startmenü-Eintrag (für „Nicht-Steam-Spiel hinzufügen“), Logs öffnen, Log-Paket, Cache leeren.

## Bedienung

- Maus, Tastatur und Controller.
- Controller: Steam-Input im Spielmodus oder jedes evdev-Gamepad.
  - Hoch/runter wandern durch die Bedienelemente, links/rechts wechseln innerhalb einer Zeile.
  - A wählt, B geht zurück, LB/RB wechseln den Reiter, Start spielt.
  - `LEONUESEN_PAD=0` schaltet den Controller ab.
- Tastatur: Tab/Pfeile, Enter, Strg+Tab für den Reiter, F5 spielt.

## Bauen und Prüfen

Der Workflow `leonuesen-larp.yml` hat dafür den Job `launcher`. Er läuft unter Ubuntu 22.04 (glibc ≤ 2.35), macht
`cargo test` und `cargo build`. Das Ergebnis kommt mit `LAUNCHER=…` aus `appimage/build.sh` ins AppImage.

Lokal: `RUSTUP_TOOLCHAIN=stable cargo test --release` in diesem Ordner. Die Toolchain-Datei im Wurzelordner gehört
zu larp und zielt auf Windows.

Für Bildschirmfotos ohne AppImage reicht `LEONUESEN_GUI_TAB=start|grafik|pfade|saves|updates|info` und
`LEONUESEN_*` von Hand.
