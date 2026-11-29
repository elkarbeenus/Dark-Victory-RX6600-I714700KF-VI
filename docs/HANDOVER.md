# Übergabe für neue Sitzungen (Stand 29.11.2026, v0.9.0-test.31 = Code von test.29)

Diese Datei wird bei jedem Build aktualisiert. Eine neue Sitzung liest sie zuerst und setzt hier an: Stand, Messwerte,
Regeln, Plan. Antworte dem Besitzer immer auf Deutsch. Lies alles, bevor du etwas änderst, und prüfe den Plan selbst
kritisch – eigene bessere Ideen sind ausdrücklich erwünscht.

## Projekt
- Leonuesen Dark: Kompatibilitätsschicht (Rust, Windows-Code unter Proton), die einen Xbox-Series-Titel unter Linux/SteamOS startet. Verpackt als ein AppImage mit Launcher (egui), F1-Menü im Spiel und Updates im Programm.
- Besitzer und Tester: elkarbeenus. Testsystem: Ryzen 7 5800X3D, RX 6600 XT 8 GB (Resizable BAR aus), 32 GB RAM, SteamOS-Desktop, Proton Experimental, Steam Controller.
- Repo: github.com/elkarbeenus/Dark-Victory-RX6600-I714700KF-VI (öffentlich, Umbenennung angekündigt), Arbeitszweig `main`. Privates Backup: elkarbeenus/test (`git push --force https://github.com/elkarbeenus/test HEAD:refs/heads/main`).
- Basis: Dark VIctory (darksidexc) ← … ← Marvisak/VIctory. Vollständiger Verlauf und alle Schalter: `docs/HISTORY.md`.

## Feste Regeln (immer einhalten)
- Niemals Spieldaten in Commits, Issues oder PRs: keine Archive, Programme, Shader, Texturen, Audio, keine Logs oder Berichte, die sie zitieren.
- Keine Schlüssel, keine Entschlüsselung, keine Schutz-Umgehung. Nichts online (keine Xbox-Live- oder Publisher-Dienste).
- „Reparieren, nicht abschalten“, „nicht verschlimmbessern“. Code-Bezeichner nicht umbenennen.
- Doku neutral, ohne Spielnamen. README zweisprachig EN/DE, professionell, keine echten IPs, keine Hinweise auf Spielkopien.
- Übernahmen aus anderen Forks nur einzeln und abschaltbar, nie Voll-Merge (ein Voll-Merge in test.18 gab Wachsgesichter).
- Keine Builds für Kleinigkeiten. Die Testzeit des Besitzers ist knapp: wenige, gezielte Testbitten.
- Diese Datei bei jedem Build aktualisieren (Stand, Messwerte, Plan), dazu README (EN/DE) und Backup.
- Merge in fremde Repos nur mit OK des Besitzers.
- Commits enden mit `Co-Authored-By:` und der Session-Zeile deiner Umgebung.

## Bauen und Veröffentlichen
- Lokal geht kein Windows-Build. Alles läuft über GitHub Actions:
  - `git push dark HEAD:main` startet CI (Windows: clippy mit -D warnings und rund 400 Tests) sowie den Menü-Build.
  - `git push dark HEAD:refs/heads/release/v0.9.0-test.N` baut das AppImage-Release. Der Updater im Programm bietet neue Tags an.
- Wackelige Tests im watch-Modul schlagen manchmal fehl: `gh run rerun <id> --failed`.
- Das Release immer prüfen: Assets über die REST-API laden, `sha256sum -c`, `--appimage-extract`, mit grep nach neuen Strings suchen.
- Die Menü-Crate (packaging/menu) hat Edition 2021: keine let-chains dort.
- Logs: neben dem AppImage `Leonuesen-master.log` (Link aufs neueste), alle unter `~/.local/share/leonuesen/logs/`. Debug-Knopf im Startfenster = Diagnose-Build (victory-diag.exe) mit Teilzeiten.

## Stand v0.9.0-test.31 (= Code von test.29, Entscheidung des Besitzers)
- test.30 (78545c7, HUD-Ebene über jedes eigene Zwischenbild) ist per Revert zurückgenommen: Das HUD flackerte nicht mehr,
  aber die fps fielen beim Besitzer deutlich. Ausgangspunkt für alles Weitere ist test.29. Der Code unter `crates/` ist
  identisch mit 39f9826 („README: test.29“), dem letzten Commit vor test.30.
- test.31 ist dieser Stand als Release (7891d58 und README), damit der Updater test.29 wieder anbietet.
- Ziel des Besitzers: **30 fps stabil**, am Ende nativ 30 oder nahe dran (mit Frame-Gen 2x darüber). 30 werden schon
  erreicht, aber nicht gehalten.
- FSR 2x Frame-Gen ist Standard und sieht gut aus.
- Eigene Frame-Gen 2x/3x/4x (`crates/victory-gpu/src/interp.rs`, nach LakuenRecomps vk_framegen), live umschaltbar im F1-Menü.
  Bekannter Fehler (wie in test.29): Mit eigener 2x wechseln Minimap und Icons von Bild zu Bild (die HUD-Ebene geht an
  den FidelityFX-Swapchain, unsere Zwischenbilder haben sie nicht). Mit FSR 2x tritt das nicht auf.
- Grafikmenü „Eigene Werte“ mit PC-Stufen: Sichtweite (lodScale), Gras, Objektdichte (smallCullThreshold), Textur-Streaming, Spiegelungen, Wasser, Anisotropie. Wirkt nach „Spiel neu starten“. Bevölkerungsdichte gibt es nicht.
- Fixes und Ports bis test.29:
  - Placed-View-Fix aus VIctory-AMD (Einbruch nach 30 min weg)
  - DSP-Faltung (Telefon/TV hörbar)
  - Ambient-Violett-Filter
  - Bewegungsunschärfe ganz aus
  - Textur-Aufräumen sanfter
  - Tabellen-Memo für eigene Plätze
  - asyncComputeEnabled=false
- Werte des Testers: „Dunkle Bereiche“ (VICTORY_AMBIENT) 0.8, Eigene Werte mit Sichtweite 0.3.

## Offene Punkte
- HUD-Wechsel mit eigener 2x: erst wieder angehen, wenn klar ist, warum der test.30-Weg die fps kostete. Ein neuer
  Versuch nur abschaltbar (Umgebungsvariable, standardmäßig aus) und mit Vergleich `summary: … fps` gegen test.29.
  Was test.30 im eigenen Modus anders machte: `fg.register_ui(None, …)` in jedem Bild (die HUD-Ebene ging nicht mehr an
  FidelityFX), ein Overlay-Pass in voller Auflösung, eine SRV pro Bild. Ob der Verlust echt war oder nur MangoHud anders
  zählte, ist ungeklärt.
- Auf der Straße mehr Texturfehler (aufploppen/flackern) mit eigener 2x als mit FSR 2x. Prüfen mit FSR 2x an derselben
  Stelle und mit Sichtweite 0.3 gegen Standard.
- Empfehlung an Tester: FSR 2x (bestes Bild, keine HUD-Fehler).

## Messwerte
- Normal gespielt (test.29, Eigene Werte): im Schnitt 17 echte fps, Median 13. Im Stand 20–26, beim Fahren 14–20 (mit FSR 2x angezeigt etwa 20–35).
- Debug-Log beim Fahren (8.300–8.900 Draws/Bild, Diagnose etwa 6 fps), Summe über alle Aufnahme-Threads pro Bild:

| Posten | Anzahl × Zeit je Aufruf | Summe/Bild |
|---|---|---|
| draw: bind | 8.577 × 34,8 µs | 299 ms |
| indirect: prepare | 7.347 × 40,1 µs | 295 ms |
| bind: descriptor tables | 17.177 × 19,1 µs | 328 ms |

  Aufteilung von „bind: descriptor tables“:

| Teil | Anzahl × Zeit je Aufruf | Summe/Bild |
|---|---|---|
| Kopien bekannter Views | 121.024 × 0,8 µs | 99 ms |
| Erkennung + eigene Plätze | | 51,6 ms |
| bekannt, aber neu bereitgemacht (Epoche) | 8.800 × 5,1 µs | 45 ms |
| Konstantenplätze | 21.861 × 1,3 µs | 28 ms |
| dynamische Plätze | | 9 ms |
| Schlüssel | | 5,6 ms |
| unaufgeschlüsselt | | ~85 ms |

  Außerhalb der Tabellen: root views 38 ms, Textur-Uploads 18 ms und etwa 130 ms noch nicht aufgeschlüsselt.
- Übergabe-Thread: 80–94 ms/Bild (Kopien zur Karte 50–55 ms, Zurückkopieren 19–28 ms). Beide Seiten liegen nahe an der Bildzeit.
- Die GPU rechnet nur etwa 18–25 ms pro Bild: Sie ist nicht die Grenze. Der Shader-Cache ist warm, Vorbau bringt nichts.

## Ziel und Plan
- Meilensteine:
  - M2: 30 fps angezeigt mit Frame-Gen (nahezu erreicht)
  - M3: richtige Darstellung, mehr native fps (nächstes Ziel 24 echte, Ansporn 30)
  - M4: 30 nativ, dann x2 auf 60
- Großer Umbau, beide Seiten:
  1. Deskriptortabellen pro Draw billiger (`crates/victory-gpu/src/draw.rs`: `tables()`, `table_entry()`; `descriptor/host.rs`: `make_listed()`, `copy_from`):
     - Kopien einer Tabelle bündeln (ein CopyDescriptors)
     - „bekannt, neu bereit“ vermeiden (was bewegt die Epoche: `HostList::changed_something` bei transition, settle, twins_written, defer_copy, defer)
     - Konstantenplätze billiger
     - Allokationen und Schleifen in `tables()` entfernen
     - die übrigen ~130 ms in draw bind/indirect prepare erst messen
  2. Übergabe-Thread entlasten: Kopien und Zurückkopieren auf Helfer-Threads oder die GPU. Vorbilder in trustno1-coder/VIctory-NVIDIA (dort meist standardmäßig aus): SNAP/SEND_BESIDE 059e5c5, FRONT_SIFT 4e42a1d / FLUSH_SIFT c2aaf90, CBV_ONCE 311cbba, 8-GB-Texturpriorität 739f833. Die Patches lassen sich nicht sauber anwenden: von Hand übertragen.
  3. Texturen, die in der Welt aufploppen oder flackern: Warnungen „texture … changed after its upload … uploaded again“ und das Textur-Aufräumen ansehen.
- Jede Optimierung abschaltbar über eine Umgebungsvariable, im README mit EN/DE-Zeile.

## Zum Schluss jeder Arbeit
Diese Datei im selben Format aktualisieren: Stand, Version, was geändert wurde (Commits), Messwerte, offene Fehler,
nächster Plan – damit die nächste Sitzung (auch von einem anderen Konto) nahtlos weitermacht.
