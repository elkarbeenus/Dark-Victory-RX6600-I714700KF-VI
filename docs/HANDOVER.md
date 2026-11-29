# Übergabe für neue Sitzungen (Stand 29.11.2026, v0.9.0-test.35)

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

## Stand v0.9.0-test.35
- Ziel des Besitzers: **native fps** (Frame-Gen ist für ihn abgehakt, Texturen laden passt). 30 fps nativ als Ziel.
  Er testet morgens; nachts arbeitet die Sitzung allein und baut am Ende ein großes Paket.
- **Basis in der Test-Szene (Haus → Auto → Fahren): 8–9 echte fps, 115–123 ms/Bild, Vorbereitung 82–86 ms,
  8.200–9.000 Draws.** test.29, test.31, test.32 und test.34 liegen gleichauf; test.33 war schlechter (6,9). Was sich
  „flüssiger“ anfühlt, war FSR-Frame-Gen gegen eigene 2x, nicht die echten fps.
- Verlauf heute: test.31 = test.29 (test.30 raus). test.32 Epoche/Quick-Guard/Overlay: kein Gewinn. test.33 Ruhe nach
  Bildzeit: Kopien ×4, schlechter. test.34: eigene Frame-Gen ohne FidelityFX (dann eigener Hochskalierer des Spiels
  möglich): Zurückkopieren 17–20 → 9–10 MB, aber **keine fps** – die Kosten hängen nicht an MB, sondern an Verwaltung
  (Sperren, Faults, ~6.000 Refresh-Bereiche, 41 Submissions/Bild).
- test.35 (Commits 9f13e89, 46cc657, 0775caf, 307dda2): **`VICTORY_GUARD_OUTSIDE` (an)**: `watch::guard` schützt Läufe
  mit losgelassener Wächter-Sperre (`protect_outside`, `arm_blocks`): unter der Sperre `Guards::arming` notieren,
  VirtualProtect ohne Sperre, danach `protected`/`clean` notieren. Geöffnetes dazwischen (`disturb` aus `open`,
  `title_memory_changed`, views-mapped) → `disturbed` → wieder schreibbar, `opened`, nicht sauber. Andere Nehmer lassen
  arming-Blöcke aus und warten am Ende (`wait_armed`, Condvar `ARMED`), der Fault-Handler wartet ebenso. Läufe mit
  Alias-Ansichten (`elsewhere`) bleiben unter der Sperre. Test `takings_outside_the_lock_lose_no_write` (echte Faults,
  eine Ansicht und zwei). Debug-Lauf: `VICTORY_AB=30,VICTORY_GUARD_OUTSIDE` (AppRun), Zeilen „A/B phase … bits 1/0“.
- Aus früheren Builds weiter aktiv: schneller Wächter-Lesepfad (`VICTORY_QUICK_GUARD`), Overlay für eigene Frame-Gen,
  eigene Frame-Gen ohne FidelityFX bei LEONUESEN_FRAMEGEN=2|3|4. Aus: Epoche (`VICTORY_FIRST_USE_KEEPS_EPOCH`),
  `VICTORY_REST_FRAMES`, `VICTORY_INTERP_TRUST`.
- Werte des Testers: „Dunkle Bereiche“ 0.8, Eigene Werte (LOD 0.30, Gras 0, Cull 2.5–4.0, TexSpeed 14, SSRO 1),
  Vollbild, Hochskalierung zuletzt „Spiel“.

## Offene Punkte (zuerst mit dem test.35-Log klären)
- Debug-Lauf: „A/B phase … bits 1 on [VICTORY_GUARD_OUTSIDE]“ gegen „bits 0“ (mean/median ms). Normal-Log: `summary:`
  gegen 8–9 fps / 82–86 ms Vorbereitung. Im Debug-Log außerdem „waits for the write trackers' locks … guards N ms“
  (test.31: 145–183 ms).
- Grafikfehler/Flackern neu? Dann `VICTORY_GUARD_OUTSIDE=0` gegenprüfen.
- Der Tester findet FSR-Frame-Gen flüssiger als eigene 2x; HUD-Flackern gab es nur mit eigener 2x (in test.29).
- Unschärfe in der Ferne mit Hochskalierung „Spiel“ (nah scharf): Schärfe-Regler hilft nur nah; offen.

## Nützliche Upstream-PRs (Marvisak/VIctory, `git ls-remote … refs/pull/*/head`, Titel in einer Sitzung gesammelt)
Unser `watch.rs` ist ein anderer Entwurf (5.200 Zeilen gegen 1.450): nur Ideen übernehmen, nicht Code.
- Wächter: #3516 (Schutz außerhalb der Sperre, umgesetzt als test.35), #3035 (Faults lesen ohne Sperre), #3585 (ein
  Sperr-Durchgang pro Refresh-Batch), #3615, #3341/#3343 (Öffnen pro Seite).
- Aufnahme-Seite: #3831/#3832 (RwLock-Maps, `HostHeap::kept` geteilt, Freigabe dynamischer Slots gebündelt), #3218
  (dynamische Slots als 64-Bit-Bitmap), #3107 (doppelte RT-Bindungen cachen), #2911, #3654.
- Übergabe: #3096 (CPU-Arbeit beim Vorbereiten), #3144/#3145 (Freigaben vom Übergabe-Thread weg), #3449/#3431
  (asynchrone Übergabe, opt-in), #3305.

## Messwerte
- test.34 Normal (Log 19:54, eigene 2x ohne FidelityFX, Hochskalierer Spiel): 8,3 fps, 123 ms/Bild, Vorbereitung 82,5
  (Kopien 47,5 bei 145–185 MB, zurück 22,3 bei 9–10 MB), Karte 45 %, 8.224 Draws; Wächter 445–454 Blöcke geschützt,
  659–677 Faults pro Bild.
- test.29 erneut (Log 20:02, FSR-Frame-Gen): 8,4 fps, 122 ms/Bild, Vorbereitung 86,2 (Kopien 49,9, zurück 25,6),
  Karte 65 %, 8.985 Draws.
- Debug test.31, Aufnahme-Teile pro Bild (alle Threads): Tabellen 287 ms (15.201×), indirect prepare 276, draw bind 228;
  in Tabellen: bekannte Views kopiert 77 ms (109.000×0,7 µs), bekannte Tabellen neu bereit 51 ms (7.312×7 µs),
  eigene Plätze 34 ms (64.869×, 94 % schon bereit), Konstantenplätze 23 ms.
- test.33 Normal-Build (Log 19:33): 122 s Spiel, **6,9 echte fps**, 162 ms/Bild, preparing 130 ms (copies 84,6 ms bei
  590–730 MB, zurück 27,4), Karte 56 %. Wächter: 268–350 Blöcke geschützt, 306–382 Faults, ~260 davon „heiß“; Bildzeit
  130–173 ms. Upscaler: FSR (LEONUESEN_UPSCALER=fsr), Frame-Gen 1.
- test.32 Normal-Build, meist eigene 2x (Log 19:06): 184 s Spiel, 8,7 echte fps, 119 ms/Bild, preparing 83,8 ms
  (copies 47,9, zurück 28,8), Karte 67 %, 8.384 Draws. Zählzeilen: frische Tabellen 15 % bereit, eigene Plätze 96 %,
  Views 60 %; Epoche ~900–1.000 Bewegungen/Bild trotz 2.200–2.400 ausgelassener Erstnutzungen; Wächter nur 41–53 von
  ~360–510 Abfragen pro Bild ohne exklusive Sperre.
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
