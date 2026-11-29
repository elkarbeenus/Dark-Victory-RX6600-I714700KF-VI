# Übergabe für neue Sitzungen (Stand 29.11.2026, v0.9.0-test.32)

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

## Stand v0.9.0-test.32 (auf test.29/test.31 aufgebaut)
- Ziel des Besitzers: **30 fps stabil**, am Ende nativ 30 oder nahe dran (mit Frame-Gen 2x darüber). Er will große
  Sprünge pro Build, keine Builds ohne Fortschritt (test.31 war nur test.29 wieder, das kam schlecht an).
- test.31 = Code von test.29 (test.30 per Revert raus). test.32 baut darauf auf, Commits:
  - 8ce837c Epoche: Die erste Nutzung einer Textur in einer Liste bewegt `HostList::epoch` nicht mehr (`transition`,
    Vacant-Zweig), die Epoche läuft in einem eigenen Zahlenbereich pro Liste statt über einen globalen Zähler.
    Schalter `VICTORY_FIRST_USE_KEEPS_EPOCH=0`. Begründung im Code: Was ein bereitgemachter Leser liest, steht schon in
    den States der Liste; dessen Änderung bewegt die Epoche weiter. Zählzeile alle 10 s („descriptor tables a frame“).
  - 31616a1 Wächter: `watch::guard` schaut nur unter der geteilten Sperre (`inspect_guards`), wenn nichts zu schützen,
    abzudecken oder zu notieren ist (alles Nicht-Saubere ruht/ist fremd/left_alone, alles Geschützte ist sauber);
    `publish` ebenso. Schalter `VICTORY_QUICK_GUARD=0`. Zählzeile „guarded view memory asked about a frame“.
  - 07aed78 Eigene Frame-Gen: test.30-Overlay wieder drin (Anzeigen-Ebene über jedes gezeigte Bild), aber FidelityFX
    bekommt statt `None` eine durchsichtige Ebene (`Presenter::framegen_blank`, einmal mit dem Pass `blank` in
    `interp.rs` geleert). Annahme: Der fps-Verlust von test.30 kam daher, dass FidelityFX ohne UI-Ebene einen anderen
    Präsentationsweg nimmt. Schalter `VICTORY_INTERP_UI=0`. FSR 2x unverändert.
- FSR 2x Frame-Gen ist Standard. Der Besitzer meldet mit test.31 und FSR 2x keine großen Grafikfehler im Spiel.
- Eigene Frame-Gen 2x/3x/4x (`crates/victory-gpu/src/interp.rs`), live umschaltbar im F1-Menü.
- Grafikmenü „Eigene Werte“ mit PC-Stufen (lodScale, Gras, smallCullThreshold, Textur-Streaming, Spiegelungen, Wasser,
  Anisotropie). Wirkt nach „Spiel neu starten“.
- Werte des Testers: „Dunkle Bereiche“ (VICTORY_AMBIENT) 0.8, Eigene Werte mit Sichtweite 0.3.

## Offene Punkte (zuerst mit dem test.32-Log klären)
- Wirken die drei Teile? Im Normal-Log: `summary:` (fps, preparing, copies) gegen test.31 an ähnlicher Stelle
  (Haus/Straße); Zählzeilen „descriptor tables a frame … % ready“ und „guarded view memory … only looked at / taken“.
  Im Debug-Log: „waits for the write trackers' locks per frame … guards N ms“ (test.31: 1.000 Wartevorgänge, 145–183 ms).
- Eigene 2x: Flackert noch etwas (Intro-Video, Ladebildschirm, Icons)? Sind die fps gleich wie mit test.29 eigenem 2x?
  Funkelnde Lichter (Ofen, Aquarium) mit eigener 2x: Fehler der Bewegungssuche bei glitzernden Glanzlichtern, offen.
- Auf der Straße mehr Texturfehler mit eigener 2x als mit FSR 2x (aus test.30), offen.

## Messwerte
- test.31 Normal-Build, FSR 2x, Haus/Straße (Log 18:41): 171 s Spiel, **9,0 echte fps, 121 ms/Bild, preparing 82,7 ms
  (copies 47,4 ms bei 165 MB, copying back 23,8 ms bei 17–20 MB), Karte 63 %**, 7.467 Draws. MangoHud zeigt 15–24.
- test.29/30 Normal-Log (17:59, 177 s): 13,9 fps, preparing 57,2 ms (copies 31,5, zurück 17,1), Karte 51 %.
- **Der Übergabe-Thread (preparing) ist 70–80 % der Bildzeit.** Für 30 fps muss er unter 33 ms.
- test.31 Debug-Log (18:35, Diagnose etwa 7 fps, 130–140 ms/Bild):
  - preparing 59–66 ms: lists' steps 42–44 (Refreshes 32–34 ms in 53–56 Flushes mit 5.900–6.500 Bereichen, davon
    4.900–5.600 schon als unverändert bekannt), copies and fills 5–6, Kopien im Kartenspeicher 10–11, Schreibüberwachung
    fragen 6, Submission-Lock 2–3, Heap-Records 3–6. **41 Submissions pro Bild** (Thread des Titels).
  - **Wächter-Sperre: ~1.000 Wartevorgänge, 145–183 ms pro Bild auf allen Threads**, davon Aufnahme-Threads 38–53 ms.
    Schutzwechsel 20–40 ms, 1.000–1.330 Blöcke pro Bild schreibgeschützt, 474 Schreibfehler (guard faults) pro Bild.
    1.068 Seiten pro Bild nach Ruhe-Ende ganz neu genommen (~67 MB), 748 per Diff (46 MB verglichen).
  - Die 8 `victory-wide`-Threads arbeiten nur ~11 ms pro Bild: Die Refreshes warten auf Sperren, nicht auf Rechenzeit.
  - Aufnahme-Threads des Titels: 5 × ~93 ms CPU pro Bild (Diagnose), Übergabe-Thread des Titels ~68 ms.
  - Landen (Zurückkopieren): Merge 9 ms (40 ms auf 8 Threads), 5–7 ms Wächter öffnen/notieren.
- Ältere Messung test.29 (Debug, Fahren, 8.300–8.900 Draws/Bild), Summe über alle Aufnahme-Threads pro Bild:

| Posten | Anzahl × Zeit je Aufruf | Summe/Bild |
|---|---|---|
| draw: bind | 8.577 × 34,8 µs | 299 ms |
| indirect: prepare | 7.347 × 40,1 µs | 295 ms |
| bind: descriptor tables | 17.177 × 19,1 µs | 328 ms |

  Aufteilung von „bind: descriptor tables“: Kopien bekannter Views 121.024 × 0,8 µs (99 ms), Erkennung + eigene Plätze
  51,6 ms, bekannt aber neu bereitgemacht (Epoche) 8.800 × 5,1 µs (45 ms), Konstantenplätze 21.861 × 1,3 µs (28 ms),
  dynamische Plätze 9 ms, Schlüssel 5,6 ms, unaufgeschlüsselt ~85 ms (vermutlich Messaufwand).
- Die GPU ist nicht die Grenze (Karte 50–63 % ausgelastet).

## Ziel und Plan
- Meilensteine: M2 30 fps angezeigt mit Frame-Gen (nahezu), M3 mehr native fps (24, Ansporn 30), M4 30 nativ, dann x2.
- Nächste Hebel, nach Wirkung geordnet (jeweils abschaltbar, README EN/DE, Schalter in docs/HISTORY.md):
  1. **Wächter-Sperre weiter entlasten**: Der Fault-Handler (`watch.rs`, `open` unter `guards()`) und das Schützen
     (`protect`/`cover`/`protect_alias` mit VirtualProtect unter der exklusiven Sperre) halten sie. Ideen: VirtualProtect
     außerhalb der Sperre mit sauberem Protokoll (vorher genau prüfen: ein Fault zwischen Schutz und Notiz darf keinen
     Block als sauber hinterlassen), Sperre nach Bereichen teilen (Achtung: Aliase über Bereiche).
  2. **Ruhezeiten an die Bildzeit anpassen**: `VICTORY_GUARD_REST=50000` (AppRun) stammt aus Zeiten mit ~60 ms Bildern.
     Bei 100–120 ms pro Bild ruht ein jedes Bild beschriebener Block nicht über das nächste Bild: Schutz, Fault und
     ganze Kopie pro Bild (1.068 Seiten, 1.300 Schutzwechsel, 474 Faults). Vorsicht: CPU-Kopien (nicht im
     Kartenspeicher) nehmen ruhende Blöcke bei jedem Refresh ganz (kein Diff), längere Ruhe kostet dort Kopien.
  3. **41 Submissions pro Bild**: feste Kosten pro Submission (ask_once 6 ms, Heap-Records, Lock). `VICTORY_JOIN_PARTS`
     ist 4, `joinable` lässt Teile mit `Step::Copy`/`Step::Run` nicht zu.
  4. Aufnahme-Seite: `make_listed` (ein Hash-Lookup statt drei je Platz), Konstantenplätze (CBV_ONCE aus
     VIctory-NVIDIA 311cbba, dort standardmäßig aus), dann Rest von draw bind/indirect prepare messen.
  5. Übernahmen aus trustno1-coder/VIctory-NVIDIA nur von Hand: FRONT_SIFT 4e42a1d (bei uns bringt es wohl nur
     Lastverteilung: `ask_ahead` ist mit ask_once meist ein No-op), SEND_BESIDE 059e5c5 (unser send.rs ist schon
     parallel), 8-GB-Texturpriorität 739f833.
- Messbitten knapp halten: ein Normal-Log und, wenn nötig, ein Debug-Log an derselben Stelle.

## Zum Schluss jeder Arbeit
Diese Datei im selben Format aktualisieren: Stand, Version, was geändert wurde (Commits), Messwerte, offene Fehler,
nächster Plan – damit die nächste Sitzung (auch von einem anderen Konto) nahtlos weitermacht.
