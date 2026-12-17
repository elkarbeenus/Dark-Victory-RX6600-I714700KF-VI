# Ideen: Heck schmiert und Schatten zittern mit Frame Generation (RX 9070)

Stand 17.12.2026. Das ist eine Ideenliste, kein Auftrag zum Umbauen. Zuerst die Schalter-Tests in Teil A–C machen, die
brauchen keinen Build. Code nur nach OK des Besitzers ändern (Regeln unten).

## Meldung des Besitzers (17.12.)

- RX 9070 eingebaut, Deferred Lists optimiert, die Karte (M) öffnet ohne Absturz.
- Mit Frame Generation ~40 fps, in der großen Stadt 25–30.
- Beim schnellen Fahren:
  - **Heck schmiert**, also das eigene Auto hinten.
  - **Schatten zittern**: gemeint sind wohl die Sonnenschatten-Kaskaden.

## Was es schon gibt (Code und Schalter)

- `crates/larp-gpu/src/fgcar/` (PR #4132, seit test.19). Alle Fixes gelten nur für FSR-3.1-FG; FSR 4 (ML) bleibt unberührt.
  - `LARP_FG_CAR_FIX` (an): Markierung des Autos aus Stencil, Tiefe und Bewegungsvektoren (`mask.rs`, Stencil `0x40`,
    Karosserie `& 0x43 == 0x42`). Sie geht an AMDs Disocclusion-Pass (`patches/fsr3-car-disocclusion.patch`).
  - `LARP_FG_CAR_SHADOW` (an): Am Autoschatten lehnt sich die Interpolation an die echten Bilder an (`fsr3-car-shadow.patch`).
  - `LARP_FG_EDGE_FIX` (an): Bildrand ausblenden.
  - `LARP_FG_VEHICLE_PASS` (**aus**, in `larp.conf` `VPASS=1`): eigenes Zwischenbild um das eigene Fahrzeug und dessen
    Sonnenschatten (`compose.rs`/`compose.hlsl`).
    - Liest die Schattenmaske von `CS_ShadowRenderTiledCascades` (`191ecaed66eea3b1`).
    - Kostet laut Doku 5–6 ms GPU je erzeugtem Bild auf einer RX 7600M XT.
- Pacing: `LARP_FG_PACE_MADE` (an), `LARP_FG_MIDFRAME` (unter Proton an), `LARP_EVEN_PACING` (aus, hier nie gemessen).
- Profil `9070`: Series X, `SCALE=quality` (1280×720 → 1080p). Bei `FG=fsr` greift `CAP_NOFG=60` als Titel-Cap, das wird
  in der Stadt nie erreicht; die Basis läuft also ungedeckelt mit 25–40.
- HANDOVER test.21: Die 9070 ist **CPU-gebunden**. 4K und 1080p liefern dieselben fps, das Spiel wartet 0,0 ms auf die GPU.
  Die GPU hat also Luft für teurere Bildqualität.

## A. Zuerst prüfen (nur Logs, kein Eingriff)

1. In `play.log` nachsehen, welcher Generator wirklich läuft:
   - `FSR frame generation fixes: AMD's passes swapped for ours` mit `provider`: Die Fixes sind aktiv.
   - `... AMD's passes not found; off`: Die Fixes sind aus, die DLL passt nicht (verlangt 4.0.2.4555).
   - Steht als Provider FSR 4.x (auf RDNA 4 möglich), greifen die Auto-Fixes nicht. Dann `LARP_FSR_FG_VERSION=3.1`
     testen.
2. In `starts.log` nachsehen: `fg=`, `vpass=`, `defer=`, `scale=`, `cap=`.
   - Bei `fg=lsfg2/3` (Lossless) gibt es keine Bewegungsvektoren, das Heck schmiert dort zwangsläufig. Dann `fsr`
     nehmen.
3. Fenstergröße prüfen. HANDOVER 09.12.: Das Spiel lief in einem Fenster mit 1823×990, die FG-Bilder wurden skaliert.
   Prüfen, ob die Warnung noch im Log steht. Echtes Vollbild mit 1920×1080 testen (Spielmodus/gamescope).

## B. Heck schmiert: Schalter-Tests

Gleiche Strecke, je 2–3 min, schnell fahren. Mit dem Handy filmen und fps notieren.

1. **`VPASS=1`** (`LARP_FG_VEHICLE_PASS=1`). Dafür ist der Pass gebaut: eigenes Auto und sein Schatten. Seit 09.12. offen,
   der Besitzer hat ihn nie getestet. Die 5–6 ms GPU sind mit der 9070 drin, weil sie CPU-gebunden ist.
2. **Render-Auflösung hoch**: `LARP_UPSCALER_SCALE=native` (oder `ultra quality`).
   - Wahrscheinlich ohne fps-Verlust (CPU-gebunden).
   - FG bekommt dann feinere Tiefe, Vektoren und Stencil. Die Kante der Automaske wird genauer, und Schattenkanten
     werden ruhiger.
   - Hilft es, als Profil-Wert (`SCALE`) oder neue Option vorschlagen.
3. **MVFG statt FSR** (`FG=mvfg`; das Menü sagt „kein Schmieren am Auto“) im A/B-Test.
4. **Basis-fps**: AMD legt FSR-3-FG auf etwa 60 fps Basis aus. Bei 25–30 fährt das Auto zwischen zwei echten Bildern weit,
   und die Lücke hinter dem Heck wird groß. Jede Basis-fps aus Deferred Lists und Co. hilft hier direkt.
5. Was genau schmiert? Karosserie, Rücklichter und Glow, Auspuffrauch oder die Straße direkt dahinter?
   - Rücklicht-Glow und Rauch haben kein Stencil-Bit und keine eigene Tiefe, die Maske erfasst sie nicht.
   - Das klärt ein Standbild-Vergleich vom Video.

## C. Schatten zittern: Schalter-Tests

1. **Mit FG an und aus vergleichen.** Zittert es auch ohne FG, liegt es nicht an FG, sondern an Kaskaden, RT-Schatten
   oder Upscaler (dann weiter mit 4.–6.).
2. **Pacing** (zittert nur mit FG):
   - Die Basis schwankt ungedeckelt zwischen 25 und 40. Dadurch kommen die Bilder ungleichmäßig, und bei Tempo
     „zittern“ scharfe Schattenkanten sichtbar.
   - Testen:
     - fester Cap `CAP=30` (Stadt) oder `40`
     - `LARP_EVEN_PACING=1`
     - `LARP_FG_MIDFRAME=0` (Midframe ist für GPU-gebunden gedacht, die 9070 ist es nicht)
   - Messen mit `LARP_CARD_TIMES=1`: Die Zeile `frame generation shown` zeigt die Abstände der gezeigten Bilder.
3. **Deferred Lists** (`DEFER=0` gegen `1`). Neu seit test.21, deshalb im A/B-Test prüfen.
   - Verdacht nur bei `VPASS=1`: `draw.rs::shadow_written` liest die View der Schattenmaske, wenn der Dispatch übersetzt
     wird. Mit Deferred Lists passiert das später auf Worker-Threads. Hat der Titel die Deskriptor-Tabelle bis dahin
     neu beschrieben, bekommt der Vehicle-Pass eine falsche oder alte Maske.
4. **RT-Schatten**: `rt_directional_shadows` und `rt_dynamic_shadows` auf `off`, gegen den Standard vergleichen.
   - RT-Schatten werden zeitlich entrauscht und rauschen bzw. hinken bei hohem Tempo.
   - Auf RDNA 4 ist dazu `bvh4` im Spiel (`starts.log`).
5. **Schattenauflösung**: `directional_shadow_quality` höher als Series X, falls der Wert greift (GPU hat Luft).
   `directional_screen_space_shadow_quality` testen (Kontaktschatten flimmern gern bei Bewegung; laut
   `docs/recommended-settings.md` gibt 1 Sample blockige Sonnenschatten).
6. Upscaler-Auflösung wie in B.2.

## D. Code-Ideen (nur nach OK, jede als Schalter)

- Automaske am Heck breiter machen, z. B. gegen die Fahrtrichtung stärker ausdehnen (`mask.rs`, `SPREADS=4`).
  - Nur sinnvoll, wenn B.5 zeigt, dass Teile des Hecks fehlen.
  - Prüfbar mit dem Dump `LARP_FG_SHADOW_CHECK` (braucht einen Build mit Feature `diagnostics`).
- `LarpZoomRange = 0.1` (`fsr3-car-shadow.patch`) begrenzt den Zoom (FOV-Wechsel beim Beschleunigen) auf ±10 % je Bild.
  Bei niedriger Basis und harter Beschleunigung loggen, ob die Grenze erreicht wird.
- Wenn C.3 den Verdacht bestätigt: die Maskenview beim Aufschreiben festhalten statt beim Übersetzen.
- Wenn `native` hilft: eigenes Profil oder `SCALE`-Option im Launcher (Grafik-Reiter).

## Regeln für diese Arbeit

- Erst Teil A–C mit Schaltern, Ergebnisse hier eintragen. Bauen und Releasen nur auf Ansage des Besitzers.
- Jede Code-Änderung mit Env-Schalter, Doku mitziehen (`docs/environment-variables.md`, `HANDOVER.md`).
- Nur in diesem Repo arbeiten: **keine fremden Repos durchsuchen und nichts im Netz suchen, was der Besitzer nicht
  ausdrücklich sagt.**
- Kein sudo, nichts an Takt, Spannung, Lüfter oder Strom, kein Herunterfahren.

## Ergebnisse

(hier eintragen: Datum, Test, Strecke, fps, sieht besser/gleich/schlechter aus)
