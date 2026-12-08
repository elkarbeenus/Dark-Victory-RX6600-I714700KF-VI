# Leonuesen next – die neue Linie (ab 08.12.2026)

Die Linie `next` ist die Zukunft der Leonuesen-AppImage (Besitzer, 08.12.2026: „Übernehme Leonüsen Next“).
Sie verbindet den **neuen `main` von VIctory-xmem** mit **unserem Paket**.

## Warum
Am 07.12.2026 hat lobomfz/VIctory-xmem seinen `main` ausgetauscht: Der alte Stand, auf dem die xmem-Linie
aufbaut, heißt jetzt `old-main` und wird nicht mehr gepflegt. Der neue `main` (gepflegt von Tim van Oudheusden
und goldfishdev, RDNA 2, 3 und 4, gemessen auf RX 7900 XT: Strecke `downtown` 1440p FSR 4 Balanced 40,1 fps ohne
RT) hat eine eigene Geschichte. Alle neuen PRs (ab #794) zielen auf ihn.

## Aufbau
- Basis: `lobomfz/VIctory-xmem` `main` (beim Anlegen f31bd1a, 08.12.2026). Updates von dort per Merge (gleiche
  Geschichte): `git fetch https://github.com/lobomfz/VIctory-xmem +main:refs/remotes/xm/main; git merge xm/main`.
- Unser Paket aus der xmem-Linie: `packaging/` (Launcher `AppRun.sh`, Startfenster `menu`, RADV-Build, Wineserver,
  `build.sh`, Tests), `.github/workflows/xmem-appimage.yml` (einziger Workflow; der Flatpak-Workflow von upstream
  ist entfernt), `CLAUDE.md`, `docs/HANDOVER.md`, `docs/LEONUESEN-XMEM.md` (Geschichte).
- `packaging/appimage/LINE` = `next`: Datei `Leonuesen-next-x86_64.AppImage`, Cache `cache-next`, Tags
  `next-vX.Y.Z-test.N`, der Updater bietet nur `next-` an. Läuft neben der xmem-AppImage, ohne sie zu stören.
- Presets (`presets/*.conf`) sind die des neuen Kerns (#794, `VICTORY_FSR` statt `VICTORY_FSR_4K`).

## Anpassungen an den neuen Kern
- Launcher: `VICTORY_FSR` statt `VICTORY_FSR_4K`; Frame-Generation nur `VICTORY_FIDELITYFX_FRAMEGEN=1` (der Kern
  kennt kein ML-`4` und keine Series-S-Frame-Gen) mit `_DIRECT=1` und `VICTORY_UI_PLANE=3840x2160` (sonst glitcht
  das HUD); Nachschärfen → `VICTORY_FSR_SHARPNESS` (FSR 4s RCAS); `--bench` nur `downtown|drive|none`; der
  Updater filtert nach der Linie.
- In den Kern portiert (aus der xmem-Linie): `VICTORY_LOG_FILE` (Programm-Log unter Proton), `VICTORY_PAD_ONLY`
  (Steam Controller: B nicht als Esc), `VICTORY_FULLSCREEN_POS` (Monitorwahl).
- Noch nicht portiert (Schalter im Startfenster wirken hier nicht): Geometrie auf der Karte, Nachtlicht, die
  Lichtschätzung `VICTORY_AMBIENT*` der xmem-Linie, Pad-Aufnahme (`--record`/`replay`), FG-Fahrzeugkorrektur.
  Nach den ersten Messungen entscheiden, was davon der neue Kern braucht.

## Versionen
- `next-v0.2.0-test.1` (08.12.2026): erste Version: neuer Kern f31bd1a + unser Paket.
