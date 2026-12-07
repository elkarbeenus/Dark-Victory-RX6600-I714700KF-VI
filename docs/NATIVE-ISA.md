# Machbarkeit: Konsolen-Code direkt auf RDNA2 (RX 6600 XT)

Stand 07.12.2026 abends, ohne Build, nur Lesen und Zählen. Frage des Besitzers: Was müsste technisch passieren,
damit die 6600 XT die Shader des Titels so ausführt, wie die Konsole sie mitbringt, statt sie über
DXIL → vkd3d-proton → SPIR-V → ACO neu zu übersetzen?

## Warum

Heute bekommt die Karte ~1,5 Befehle je Konsolenbefehl und braucht 192–256 statt 128–146 VGPRs. Damit laufen 4–5
statt 6–7 Wellen je SIMD (HANDOVER, Shader-Befund 07.12.). Die Kartenzeit verteilt sich flach auf ~10.800
Aufrufe je Bild: Compute ~19 ms, Mesh ~9 ms. Es gibt also keinen einzelnen Shader, den man reparieren könnte. Der
Verlust steckt im Übersetzungsweg selbst. Konsole (Series S/X) und RX 6600 XT sind beide RDNA2.

## Ergebnisse

Geprüft wurden alle 25.985 Programme aus `known-shaders.bin` (2.763 Compute, 8.765 Mesh, 12.069 Pixel, 2.193 Vertex,
195 ES) mit zusammen 44,0 Mio. Befehlen. Gegengeprüft hat LLVM 22 (`libLLVM.so` des Systems), dessen
AMDGPU-Disassembler für `gfx1032` (Navi 23). Die Werkzeuge liegen lokal und kommen nicht ins Repo:
`runs/tools/isa_dump.rs` (Example) und `compare.py`.

### 1. Befehlssatz: passt zu 98,9 %

- 98,9 % der Befehle sind für gfx1032 bitgleich gültig, mit gleicher Länge und gleichem Namen.
- Die Raytracing-Befehle (`image_bvh_intersect_ray`, `image_bvh64_intersect_ray`) sind byte-identisch mit dem, was
  der gfx1032-Assembler erzeugt. Dass LLVMs Disassembler sie ablehnt, ist dessen Grenze, kein echter Unterschied.
- `v_dot4*` fehlen auf gfx1010, gfx1032 hat sie. Die Konsole ist im Kern also RDNA2 mit den alten RDNA1-Befehlen
  MAC/MAD f32. gfx1010 dekodiert 99,8 %, es fehlen dort nur BVH und dot4.
- Abweichungen, die auf gfx1032 fehlen (gfx10.3 hat sie gestrichen), jeweils mit gleich langem Ersatz:

| Konsole | Anzahl | Ersatz auf gfx1032 | Unterschied |
|---|---:|---|---|
| `v_mac_f32` (VOP2) | 239.402 | `v_fmac_f32` | fused statt Mul+Add (genauer, minimal anders gerundet) |
| `v_mad_f32` (VOP3) | 140.829 | `v_fma_f32` | wie oben |
| `v_mac_f32` (VOP3) | 10.805 | `v_fmac_f32` VOP3 | wie oben |
| `v_madak_f32` | 8.418 | `v_fmaak_f32` | wie oben |
| `v_mad_legacy_f32` | 24.713 | `v_fma_legacy_f32` | keiner: RDNA2 führt es ohnehin fused aus (Übersetzer `legacy_fmad`) |
| `v_nop` in VOP3 mit Operanden | 51.999 | `v_nop`/`s_nop` gleicher Länge | keiner |

- Kein Ersatz ändert die Länge. Sprünge und Konstantentabellen hinter dem Code bleiben also, wo sie sind.
- Jedes Programm hat mindestens eine Stelle (das VOP3-`v_nop`). Ein Patcher muss also jedes Programm anfassen, aber
  nur Wort für Wort.

### 2. Compute-Shader: sauber

2.763 Programme mit 15,6 Mio. Befehlen:

- **kein Scratch** (`SCRATCH_EN` 0 bei allen)
- **kein GDS**, kein `ds_ordered`/`ds_gws`, kein `s_sendmsg`, kein `s_getreg`
- vorhanden sind nur: `s_setreg_imm32` (Rundung/Denormals, nativ), `s_inst_prefetch` (auf gfx10.3 vorhanden) und
  `s_getpc`/`s_setpc` (Code-relative Tabellen, passen, wenn Code und Daten zusammen hochgeladen werden)
- **User-SGPRs 4–14**, also unter 16. Zwei bleiben frei, falls der Treiber eigene braucht.
- Dahinter Standard-TGID (x / xy / xyz) und Thread-IDs in v0–v2. `COMPUTE_PGM_RSRC2` steht im Record, das Layout ist
  damit vollständig bekannt.
- LDS bei 502 Programmen (Größe im Record), wave32 bei 1.597 und wave64 bei 1.166 Programmen. RDNA2 kann beides.
- Ressourcen kommen über die Root-Signatur der Konsole in User-SGPRs an:
  - Tabellen: eine 32-Bit-Heap-Adresse, darin echte GFX10-Hardware-Deskriptoren
  - Root-Konstanten, 64-Bit-Puffer-Adressen
  - feste Sampler
- Globale Speicherzugriffe (`global_load*`, ~8.000) nutzen 64-Bit-Titeladressen.

### 3. Speicher: machbar mit einer RADV-Änderung

- xmem legt den Titelspeicher schon heute in die Karte (gepatchtes RADV, `radv_um`). Allerdings liegt er an
  `arena_va + (Titeladresse − 4 MiB)` im hohen Adressbereich.
- Damit Zeiger und Deskriptoren des Titels unverändert gelten, müsste die Arena **an der Titeladresse selbst** liegen:
  4 MiB bis 128 GiB im unteren Adressbereich.
- RADV legt eigene Objekte bei Karten ab GFX9 in den hohen Bereich (`address32_hi = 0xffff8000`). Der untere Bereich
  ist praktisch frei, `ac_drm_va_range_alloc` nimmt eine Wunschadresse.
- **Risiko:** gering bis mittel. Zu klären ist, ob der Kernel 4 MiB… erlaubt und ob nichts anderes dort liegt.

### 4. Texturen: Puffer passen, Bilder brauchen Ersatz-Deskriptoren

Die Karte meldet `GB_ADDR_CONFIG 0x343`: 8 Pipes, 8 Packer, RB+.

| | Pipes | Packer |
|---|---:|---:|
| Series S | 8 | 4 |
| Series X | 32 | 8 |
| RX 6600 XT | 8 | 8 |

- Lineare Puffer und nicht-XOR-Bilder sind gleich.
- XOR-Swizzles (`_X`) hängen an Pipes und Packern und passen nicht. Solche Bilder müssen weiter auf PC-Kopien zeigen,
  so wie der Emulator sie heute anlegt (`victory-formats` texture, `texlate`).
- **Lösung:** Der Shader bekommt einen Zeiger auf eine Schatten-Tabelle mit denselben Offsets:
  - Puffer-Deskriptoren werden 1:1 kopiert.
  - Bild-Deskriptoren zeigen auf die PC-Kopie (rohe Bytes per `VK_EXT_descriptor_buffer` `vkGetDescriptorEXT`).
- Der Tabellenzeiger ist nur ein User-SGPR-Wert, wir setzen ihn selbst. Das Format der Deskriptoren selbst ist
  gleich: Mesa nutzt für GFX10 und GFX10.3 dieselbe Formattabelle.

### 5. Ladeweg: eigener kleiner Compute-Pfad im gepatchten RADV

Vulkan lädt keinen fertigen Maschinencode. Wir bauen RADV aber selbst (`patches/mesa.patch`, schon mit eigener
Struktur `VkMemoryAliasInfoRADV`). Ein Prototyp braucht:

1. Eine RADV-Erweiterung, die eine Compute-Pipeline aus **rohem Code + RSRC1/RSRC2 + LDS + Wellengröße** baut. Die
   User-SGPRs werden aus Push-Konstanten gefüllt; RADV kann Push-Konstanten schon direkt in SGPRs legen.
2. Im Emulator einen Schalter (`VICTORY_NATIVE_CS=1`, Standard aus). Für Compute-Aufrufe ohne XOR-Bilder würde er:
   - den gepatchten Code nehmen (Ersatztabelle oben)
   - die User-SGPRs mit den Werten belegen, die die Konsole setzen würde
   - in denselben Vulkan-Befehlspuffer schreiben, über die Interop von vkd3d-proton
3. Eine **Prüfung auf Gleichheit:** dieselben Aufrufe einmal übersetzt, einmal nativ, Ausgabe vergleichen (Bild und
   Puffer). Erst danach wird gemessen.

## Bewertung

- **Machbar: ja, für Compute zuerst.**
  - Befehlssatz: 98,9 % gleich, der Rest hat einen gleich langen Ersatz.
  - Compute nutzt nichts Exotisches.
  - Adressen gehen mit einer RADV-Änderung, die zu unserem bestehenden Patch passt.
- **Möglicher Gewinn:**
  - Compute sind ~19 ms von ~40 ms je Bild.
  - Läuft es auf Konsolen-Niveau (Befehle ×1 statt ×1,5, Register 128–146 statt 192–256, also mehr Wellen), sind ein
    Drittel bis knapp die Hälfte der Compute-Zeit drin.
  - Das wären grob **24 → 28–32 fps nativ** auf der 6600 XT. Das ist geschätzt, nicht gemessen; erst der Prototyp
    misst es.
- **Grafik (Mesh/Pixel) ist Phase 2** und deutlich schwerer: NGG-Primitive-Shader, Exporte, Pixel-Eingänge und
  Festfunktionszustand müssten nachgebaut werden.
- **Nur RDNA2.** RDNA4 (9070) hat einen anderen Befehlssatz und bleibt beim Übersetzer. Dort reicht die Rohleistung.
- **Risiken:**
  - Rundung (fused statt Mul+Add bei ~400.000 Stellen)
  - unbekannte Konsolen-Eigenheiten außerhalb des Befehlssatzes (Caches, `s_setreg`-Felder)
  - die Kohärenz der PC-Texturkopien bei Compute-Schreibzugriffen
  - der Aufwand: mehrere Arbeitstage bis zum ersten gemessenen Ergebnis

## Prototyp-Plan (falls gewünscht)

1. Patcher mit Ersatztabelle und Tests: jeder Ersatz bitgleich zu dem, was der gfx1032-Assembler erzeugt.
2. RADV:
   - Arena an der Titeladresse (Schalter)
   - Compute-Pipeline aus rohem Code
3. Emulator-Schalter `VICTORY_NATIVE_CS`: zuerst nur Puffer-Compute (ohne Bilder), Gleichheitsprüfung gegen den
   Übersetzer.
4. Messen auf der 6600 XT (A/B mit `runs/ab.sh`). Danach Bilder über Schatten-Tabellen, danach Mesh.

## Stand des Prototyps (Zweig `6600xt`)

- **Schritt 1 erledigt (07.12. abends):** `victory_shader::rdna2::patch` ersetzt die Befehle aus der Tabelle oben.
  - Tests prüfen jeden Ersatz bitgleich gegen den gfx1032-Assembler von LLVM 22.
  - Über alle 25.985 Programme ersetzt: 250.207 `v_mac_f32`, 8.418 `v_madak_f32`, 140.829 `v_mad_f32`, 51.999
    VOP3-`v_nop`.
  - Danach sind **alle Befehle für gfx1032 gültig.** Was LLVM noch ablehnt, ist nur der BVH-Befehl; der ist
    assemblergeprüft identisch und wird nur vom Disassembler nicht erkannt. `v_mad_legacy_f32` trägt bei LLVM bloß
    den neuen Namen `v_fma_legacy_f32`, die Bits sind gleich.
- **Nächster Schritt 2:** RADV
  - Arena an der Titeladresse
  - Compute-Pipeline aus rohem Code (RSRC1/2, LDS, Wellengröße, User-SGPRs aus Push-Konstanten)
- **Schritt 2a gebaut (07.12. abends):** `RADV_UM_IDENTITY=1` legt die Arena an die Titeladressen. libdrm verwaltet den
  Bereich unter 4 GiB getrennt, deshalb gibt es zwei Reservierungen, die bei 4 GiB aneinanderstoßen. Ist eine davon
  belegt, landet die Arena wie bisher hoch.
- **Schritt 2a getestet (07.12., `6600xt-v0.1.0-test.1`, walk 3 min):** stderr meldet
  „arena at the title's addresses (0x400000): yes“. Aus 28,0 fps nativ (1 % 17,2), an 27,9 (1 % 17,7); mit
  Lossless 55,9 / 55,7. Keine ERROR-Zeilen, Bilder in beiden Läufen sauber. Die Konsolenadressen gelten damit
  auf der GPU 1:1, Grundlage für Schritt 2b.

## Entwurf Schritt 2b: rohe Compute-Pipelines (Stand 07.12. abends, noch nicht gebaut)

Alles läuft über gewöhnliches D3D12. vkd3d-proton kümmert sich dabei um Barrieren, Zustand und Residency.

1. **Emulator (Schalter `VICTORY_NATIVE_CS=1`, Standard aus).** Für einen Compute-Aufruf, der in Frage kommt:
   - eine Pipeline aus einem Bytecode `VNAT` anlegen und zwischenspeichern. Inhalt: Magic, Version, User-SGPRs,
     `COMPUTE_PGM_RSRC2`, VGPRs und SGPRs der Konsole, Wellengröße, LDS-Bytes, Threads x/y/z, dann der gepatchte Code
     (`rdna2::patch`).
   - eine Root-Signatur nur aus 16 Root-Konstanten setzen.
   - die User-SGPRs der Konsole aus dem gespeicherten Root-Zustand füllen (`draw.rs` `Root`):

     | Root-Typ | User-SGPR-Wert |
     |---|---|
     | `Table` | untere 32 Bit von Tabellenadresse + `table_offset_dwords`·4 |
     | `Constants` | die Werte |
     | `Descriptor`/`View` | 64-Bit-Adresse auf 2 SGPRs |
     | `ResourceHeap`/`SamplerHeap` | 32-Bit-Heapbasis |

   - `Dispatch` aufrufen und danach den eigenen Bindungs-Cache ungültig machen.
2. **vkd3d-proton.** `CreateComputePipelineState` erkennt `VNAT`. Es baut die Pipeline mit einem festen,
   minimalen SPIR-V-Compute-Shader (leeres `main`, Push-Konstanten 16 Dwords) und hängt
   `VkPipelineNativeCodeCreateInfoRADV` mit Code und Werten in `pNext`.
3. **RADV (`radv_pipeline_compute.c`).** Mit dieser Struktur:
   - Shader-Cache aus.
   - Nach dem Info-Pass werden überschrieben: `cs.uses_block_id[]` (TGID-Bits aus RSRC2), `cs.uses_thread_id[]`
     (`TIDIG_COMP_CNT`), `uses_grid_size`/`uses_local_invocation_idx` = 0, `loads_push_constants` = 1,
     `can_inline_all_push_constants` = 1, `inline_push_constant_mask` = (1 << N) − 1, `desc_set_used_mask` = 0,
     `wave_size`, `block_size`.
   - Damit liegt alles so: s0–s1 die Ring-Offsets (auf GFX10.3 immer), s2… die Push-Konstanten, dahinter die
     Workgroup-IDs, v0–v2 die Thread-IDs.
   - Nach `radv_shader_nir_to_asm` ersetzt eine neue Legacy-Binärdatei den Code:
     - Code = Vorspann `s_mov_b32 s[i], s[i+2]` für i < N + Anzahl TGIDs (aufsteigend, Kodierung
       `0xBE800300 | dst << 16 | src`) + Konsolencode samt Daten dahinter.
     - Config: `num_vgprs` = max(Konsole, 3), `num_sgprs` = max(Konsole, N + TGIDs + 2), `lds_size` = Konsole.
   - Compute auf der Konsole: User-SGPRs ≤ 14, also mit den 2 Ring-SGPRs ≤ 16.
4. **Erste Prüfung:** nur Compute-Shader, deren Tabellen bloß Puffer enthalten. Danach Bilder über
   Schatten-Tabellen mit den rohen Deskriptor-Bytes der PC-Kopien.
