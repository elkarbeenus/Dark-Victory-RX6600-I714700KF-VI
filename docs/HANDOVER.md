# Übergabe für neue Sitzungen (Stand 01.12.2026, v0.9.0-test.39)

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

## Stand v0.9.0-test.39
- AppImage bringt **RADV aus Mesa 26.3.1** mit (`packaging/mesa/build-radv.sh`, Job `mesa` in appimage.yml: Ubuntu
  22.04, glslang 16.6.0 und libdrm 2.4.134 selbst gebaut, nur RADV ohne LLVM/OpenGL, Plattform X11, höchstens
  GLIBC_2.34; `lib/mesa` im AppImage, `VK_DRIVER_FILES` in `setup_proton`, `LEONUESEN_SYSTEM_MESA=1` = System).
  Grund: SlaktarnVI (Linux/Proton/AMD-Fork) maß auf einem 5800X mit 9070 XT Mesa main 30 % schneller als 26.2.6;
  der Besitzer hat 26.2.0-devel. Erster Start: Pipelines neu (Mesa-Cache gilt pro Treiberbau).
- Log nennt THP (`/sys/kernel/mm/transparent_hugepage/enabled`), SlaktarnVI: +10 % mit `always` (userptr,
  `hmm_range_fault` pro Übergabe). Nur Hinweis, keine Änderung am System.
- Zweig **`xmem`** (eigene Linie, nicht mergen): VIctory-xmem (lobomfz, 37bb30f) unverändert + Leonuesen-Launcher
  im xmem-Modus (`docs/LEONUESEN-XMEM.md` dort, Workflow `xmem-appimage.yml`). Releases als Vorabversion
  `xmem-vX.Y.Z-test.N` über Zweig `xmem-release/<tag>`; der Updater von main fragt `releases/latest` und sieht sie
  nie. xmem braucht Resizable BAR für den Spielspeicher auf der Karte (ohne: im RAM).

## Stand v0.9.0-test.38
- test.38 = test.37 + drei Übernahmen aus darksidexc (Basis-Fork, misst auf RX 6600), von Hand, je abschaltbar:
  `VICTORY_AHEAD_SMALL` (an; `ask_ahead` kappt einen zusammengelegten Lauf bei `AHEAD_GAP` statt `AHEAD_MAX`, nur der
  Kern aus 2a8d10b, ohne AHEAD_MEMO/APART und deren Zähler), Series-S-Profil in AppRun `VICTORY_STORE_BESIDE=1` und
  `VICTORY_OPEN_ONE_VIEW=0` (79defa6, play.ps1 dort). Debug-A/B: `30,VICTORY_GUARD_OUTSIDE,VICTORY_STORE_BESIDE,
  VICTORY_AHEAD_SMALL` (8 Phasen, 4 min). Ungemessen bei uns; test.37 wurde vor dem Test durch test.38 ersetzt.
- Achtung STORE_BESIDE + GUARD_OUTSIDE: Ein Store im Fault-Handler kann `put_beside` auf einen Block machen, der gerade
  gearmt wird (PROTECTED gesetzt, noch nicht clean). Analyse: BESIDE bleibt gesetzt, der Block gilt danach als
  geschrieben, die Kopie der armenden Übergabe liegt danach. Der Stresstest deckt `put_beside` direkt ab, den Weg über
  `titlewrite::store` nur einthreadig. Bei verlorenen Schreibzugriffen (Wachsgesichter, alte Texturen) zuerst
  `VICTORY_STORE_BESIDE=0` gegenprüfen.
- Weitere Kandidaten (01.12. gesichtet): darksidexc cf6c116 `VICTORY_TEXTURE_SMOOTH` (Kernel-Texturlesen pro Bild
  begrenzt, Median 58 → 52,6 ms), d3037d9 Speicher-Hebel aus victory-amd; Upstream-PRs #3916 (Auffrisch-Kopien über
  den Pool, adaptive Kopierpolitik), #3913/#3915 (Indirect-Klemme), #3909 (Mark-Tabelle vor Page-Owner freigeben),
  #3922 (Bericht 8-GB-Karte ohne ReBAR), #3935 (Wächter-Entschärfung, bewusst nicht); FoxHound effe3e3 (nur Wartende
  der fertigen Pipeline wecken), c4a74c1.

## Stand v0.9.0-test.37
- **`VICTORY_GUARD_OUTSIDE` standardmäßig an** (=0 aus), Tests laufen standardmäßig damit (`OUTSIDE_IN_TEST` = true),
  Debug-Lauf A/B: `VICTORY_AB=30,VICTORY_GUARD_OUTSIDE,VICTORY_ASK_FIRST` (GUARD_BATCH nicht mehr im A/B, bleibt aus).
- Die Lücke (gefunden 01.12. mit Zweig `probe/guard-outside`, Workflow `probe.yml`, Ring-Mitschnitt der Ereignisse je
  Block, nur in Tests): In `guard()` fand die Schleife einen Block `protected`, schützte dann erst den anstehenden Lauf
  mit `protect_outside` (Sperre los), ein Schreibfehler öffnete den Block in der Lücke (`unguard`), und danach wurde er
  mit dem veralteten Befund per `cover` als sauber notiert und veröffentlicht: beschreibbar, `PUBLISHED` gesetzt
  (Spur: `publish clean=1 protected=0`), nächster Schreibzugriff ohne Fault, schneller Weg meldet nichts. Fix: nach dem
  Lauf `g.protected.contains(block)` erneut prüfen, sonst `continue` (Block ist geschrieben, gemeldet, bleibt offen).
  Probe danach: 25 Runden × 10 Tests (many_askers, takings_outside) grün, vorher Fehler in Runde 1.
- Probe-Zweig `probe/guard-outside` bleibt als Werkzeug (nicht mergen): darauf aufbauen und nach `probe/<name>` pushen, startet nur
  `probe.yml` (Windows, 25 Runden, Spur bei Verstoß im Job-Log; Artefakte sind von der Sitzung aus nicht ladbar).
- Erwartung ungemessen: Wartezeit auf die Wächter-Sperre (145–183 ms/Bild alle Threads) und Schutzwechsel 20–40 ms
  sollten aus der Sperre fallen. Bitte an den Besitzer: ein Normal-Log und ein Debug-Log (A/B) an der Testszene.
- Der Hänger aus test.35 ist weiter offen (Stall-Report abwarten). OUTSIDE ändert Wartebeziehungen (Fault wartet auf
  `wait_armed`): bei einem neuen Hänger zuerst den Stall-Report auf „a fault looked at“ prüfen, dann mit
  `VICTORY_GUARD_OUTSIDE=0` gegenprüfen.

## Stand v0.9.0-test.36
- Logs test.35 (30.11. abends): (1) Absturz nach ~3 min: ab 20:20:37 keine Bilder, Karte untätig, keine
  victory-Threads aktiv, ein title-main 99 % und einer ~38 % für 30 s, dann Wächter des Titels (Schreiben nach 0 bei
  Image+0x2215c35, aufgerufen von +0x2215eca; VKtory entschärft diesen Block). Ursache offen: Deadlock im Code der
  Schicht oder ein nie gesetzter Wert, auf den der Titel spinnt. (2) Zweiter Lauf ohne Absturz: echt 9–11 fps (am
  Ende 7–8), 90–130 ms/Bild, Vorbereitung 55–90 ms (Kopien 27–43, Zurückkopieren 19–27), Karte 60–78 % ausgelastet,
  5.000–8.800 Draws. FSR-Frame-Gen: real_fps = generated_fps (≈10 + 10 → Overlay 19–22); eigene 2x: ~10 Zusatzbilder/s.
  „Zeitlupe“ = 10 echte fps + Frame-Gen-Verzögerung; ob der Titel seine Zeit bei niedriger Bildrate bremst, ist
  unbewiesen (VKtory, docs/learnings/picture-gate.md: der Titel liest die Wanduhr; Takt über frame::set_interval 30 fps).
  Erster Start mit Spielgrafik „Leistung“: Nach 19 s F1 gedrückt, noch in der Ladephase (4 Draws, 30 fps), die beim
  zweiten Start 37 s dauerte; kein Hinweis, dass „Leistung“ schwarz macht (Besitzer gefragt, ob er den Reiter meinte).
- test.36: `VICTORY_GUARD_BATCH` standardmäßig **aus** (=1 an), A/B im Debug-Lauf mit `VICTORY_ASK_FIRST`
  (`VICTORY_AB=30,VICTORY_GUARD_BATCH,VICTORY_ASK_FIRST`).
- `VICTORY_ASK_FIRST` (an): aus FoxHound 1af17ab / VIctory-NVIDIA edbf86e8. `watch::first/ask_first/AskedFirst/ask_more`;
  in `host.rs submit` beginnt die Frage bei `late` neben den ersten Schritten (Thread „victory-ask“), danach
  `ask_once`, falls auf Flüge gewartet wurde, sonst `ask_more` für Ungehaltenes. Zähler `ASKED_FIRST` im Split-Log.
  Test `an_asking_begun_first_is_made_and_more_is_asked_for`.
- Neu `stall.rs` (Thread „victory-stall“, ab erstem Present): Jede `timeline::span` notiert ihren Namen in der Zeile
  ihres Threads (ohne Uhr; Sekunden zählt der Melder). Kein Bild seit 8 s und nochmals 20 s → WARN mit allen offenen
  Spans je Thread (älteste zuerst) oder „none of our spans is open“. `VICTORY_STALL_REPORT=0`: aus.
- Bildratenbegrenzung: F1 Leistung → `LEONUESEN_FPS_LIMIT` (0/20/24/30), AppRun `hud()` hängt
  `fps_limit=N,fps_limit_method=late` an MANGOHUD_CONFIG; mit LEONUESEN_HUD=0 nur `no_display` + Limit.
- Nicht gemacht und warum: VKtorys Wächter-Entschärfung (bei echtem Hänger friert das Spiel dann endlos statt
  abzustürzen; erst die Hänger-Meldung auswerten). eikkapine-Freigabe untätiger Kartenkopien (Speicher, nicht fps).

## Stand v0.9.0-test.35
- test.35 = test.34 + `VICTORY_GUARD_BATCH` (an, 5fd4471): nach `ask_once` bewacht die Übergabe alle Bereiche ihrer
  Refreshes gebündelter Kopien (`Shadow::guarded_copy`) mit `watch::guard_ahead` (Bereiche zusammenführen, nach Adresse
  `Asking::hold`, je Bereich `guard`, Journal-Notiz mit einer Asking-Nummer, `publish`). Von Hand aus FoxHound PR #80
  (readmet3xt-lab/foxhound, Grein; aus VIctory-NVIDIA a6567e07) übertragen; dort 156 → 60 Wächter-Runden, 20 → 7 ms.
  Test `no_write_to_views_is_lost_with_batched_guards` (views_stress mit Batches). Debug-Lauf A/B:
  `VICTORY_AB=30,VICTORY_GUARD_BATCH` (AppRun). Erwartung ungemessen; mit dem Log des Besitzers prüfen.
- FoxHound v0.8.2 (30.11.) außerdem: Übergaben überlappt („next submission prepared while the current one is sent“,
  Schreibüberwachung parallel zu den ersten Schritten) – nächster Kandidat zum Übertragen.

## Vorher: Release v0.9.0-test.34, Wächter-Arbeit nicht freigeschaltet
- Ziel des Besitzers: **native fps** (Frame-Gen für ihn abgehakt, Texturen laden passt), 30 fps nativ als Ziel.
- **Basis in der Test-Szene (Haus → Auto → Fahren): 8–9 echte fps, 115–123 ms/Bild, Vorbereitung 82–86 ms,
  8.200–9.000 Draws.** test.29/31/32/34 liegen gleichauf, test.33 war schlechter (6,9). „Flüssiger“ fühlte sich
  FSR-Frame-Gen gegenüber eigener 2x an, nicht mehr echte fps.
- Lehren des Tages: Blinde Eingriffe ins Wächter-/Ruhe-Gleichgewicht schaden (test.33). Weniger MB (eigener
  Hochskalierer, test.34) bringt keine fps: Die Kosten liegen im Verwaltungsaufwand (Sperren, Faults, ~6.000
  Refresh-Bereiche, 41 Submissions/Bild), nicht in der Datenmenge.
- (Erledigt in test.37, siehe oben.) Nach test.34 auf main (nicht veröffentlicht): `VICTORY_GUARD_OUTSIDE` (9f13e89 ff., **aus**): `watch::guard`
  schützt Läufe mit losgelassener Sperre (`protect_outside`, `arm_blocks`, `Guards::arming`/`disturbed`, `disturb`,
  `wait_armed`), Test `takings_outside_the_lock_lose_no_write` besteht. **Aber**: Alle Wächter-Tests damit laufen
  lassen (OUTSIDE_IN_TEST=true) → `many_askers_tests::no_write_to_views_is_lost_between_askers` und
  `…resting_views…` schlagen fehl (Zusage: wer eine Seite schreibt und dann fragt, erfährt davon). Lücke noch nicht
  gefunden: Asking-Nummer wird nach `guard()` vergeben (writes_after), `Asking::hold` serialisiert überlappende
  Fragen; Verdacht: Schreiben über eine zweite Ansicht/`writing()`/`landed_beside` während des Armierens. Nächster
  Schritt: Test mit OUTSIDE_IN_TEST=true lokal nachvollziehen (CI-Log: watch.rs:5309), dann erst wieder einschalten.
  Befund 30.11. (CI-Lauf 46300573928, Commit 2c0c07c): Meldungen „1 views, page N, through X (2|6), asked at X:
  <alt> is not after <letzte>“ – also eine einzige Ansicht, gewöhnlicher Schreibzugriff (2) oder `writing()` + Schreiben
  (6), mit Ruhe 0 und 50 µs. Geprüft und nicht die Ursache: `put_beside`/Store neben dem Wächter (setzt BESIDE ohne
  Sperre, wird später gemeldet), `landed_beside` (Journal), Alias-Läufe (bleiben unter der Sperre), `Asking::hold`
  (serialisiert überlappende Fragen; Asking-Nummer nach `guard()`). Offen: Wege, die `guard()` ohne Journal-Notiz
  aufrufen oder Seiten „by bits“ ohne Hold beantworten (`writes_after` Zeile ~27, `published`), und `partition_journal`.
  Idee: im Test die Reihenfolge mitschreiben (faultbook) und den ersten Verstoß ausgeben.
- Werte des Testers: „Dunkle Bereiche“ 0.8, Eigene Werte (LOD 0.30, Gras 0, Cull 2.5–4.0, TexSpeed 14, SSRO 1),
  Vollbild, Hochskalierung zuletzt „Spiel“, Resizable BAR im BIOS aus.

## Offene Punkte
- Wächter-Sperre: OUTSIDE ab test.37 an; Wirkung messen. Danach: Fault-Handler (`open` unter `guards()`) und
  Sperre nach Bereichen teilen.
- Reddit-Analyse eines Nutzers (5800X3D + RTX 4080, 14–16 fps nativ) deckt sich mit unseren Daten: Engpass ist der
  Übergabe-Thread (UMA→getrennter Speicher, 40–55 Submissions, Write-Watch/Guards). Hebel dort: Übergabe-Thread
  pipelinen (Vorbereiten der nächsten Submission überlappt mit dem Senden), mehr Zero-Copy (direkt lesbare Puffer),
  Settles vermeiden. Bei uns: `late`/Relay (VICTORY_LATE_WAIT=3, VICTORY_RELAY=2) gibt es schon; Upstream #3449/#3431
  (asynchrone Übergabe-Spur, opt-in) ansehen.
- Resizable BAR beim Tester aus (256 MB sichtbar): Mit ReBAR könnten Uploads direkt in den Kartenspeicher
  (`VICTORY_SEND_BAR`, gemessen auf anderem System als Verlust); ein Versuch wert, nur mit A/B.
- Eigene 2x ohne FidelityFX: Ferne unscharf mit Hochskalierer „Spiel“.

## Stand der Szene (30.11., 15 Uhr)
- Upstream neu seit 29.11. abends: #3878 (Vergleich der Rückkopier-Bereiche einer Übergabe parallel auf dem
  Kopier-Pool, `VICTORY_PARALLEL_COPY_BACK`, aus; passt zu unseren 22–29 ms Zurückkopieren, eigener Code, nur als Idee),
  #3864 (typlose Textur-Views, Sampler-Heap), #3860/#3870/#3858 (volle Deskriptor-Heaps), #3793 (Sammel-Commit aus
  einem Fork „VIctory-32FPS“), #3861 (nativer 720p-Series-S-Modus). Rest: Werkzeuge, Konfiguration, Shader.
- VIctory-NVIDIA (29.11. 14:51): Merges „perf-shadow-refresh-hotpath“ (1ae4ca8) und „perf-single-pass-ask-once“
  (d3035ad): Feinarbeit in shadow.rs/watch.rs ihrer Linie, patcht nicht auf unseren Code, ungemessen.
- VIctory-Drumroll (liam-mcelhaney122): Forschungs-Fork (DexNom-Linie), Stufen A Deskriptoren beim Befüllen, B eigener
  Kartenspeicher statt Überwachung (174-MB-Puffer, nur-schreibende Puffer, nicht zurückkopieren was der Titel nie liest),
  C Host-Listen. Ziel laut eigenem README nicht erreicht, alles aus, 16–28 fps im Eröffnungsfilm (5600X/3080 Ti).
  **Besitzer: abwarten, nichts übernehmen.**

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
  1. **Wächter-Sperre weiter entlasten** (Schutz außerhalb der Sperre: erledigt in test.37): Der Fault-Handler (`watch.rs`, `open` unter `guards()`) und das Schützen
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
