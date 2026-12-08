# Hinweis für Claude-Sitzungen (Zweig `xmem`)

**Ab 08.12.2026 ist `next` die Hauptlinie** (Besitzer: „Übernehme Leonüsen Next … für die Zukunft“): der neue
`main` von VIctory-xmem plus unser Paket, Zweig `next`, Releases `next-vX.Y.Z-test.N`, Doku `docs/LEONUESEN-NEXT.md`
im Zweig `next`. `xmem` bleibt als bewährte Linie stehen (Basis `old-main`, upstream nicht mehr gepflegt).

Lies zuerst `docs/HANDOVER.md`: Ziele des Besitzers, Arbeitsweise, Regeln, Bauen und Veröffentlichen, Stand,
Messwerte, offene Punkte und Plan der xmem-Linie. Die Versionsliste steht in `docs/LEONUESEN-XMEM.md`.

- Antworte dem Besitzer auf Deutsch, kurz und locker.
- Pflege `docs/HANDOVER.md` und `docs/LEONUESEN-XMEM.md` bei jeder Änderung mit und sichere danach nach
  `elkarbeenus/test` (`git push -f https://github.com/elkarbeenus/test HEAD:xmem`).
- Releases nur als Pre-Release per `gh workflow run xmem-appimage.yml --ref xmem -f release_tag=xmem-vX.Y.Z-test.N`.
- **Zwei Linien (Besitzer, 07.12.2026):** `xmem` = Alltag und RX 9070 („optimiere 9070“, alles Normale);
  `6600xt` = Prototyp „Konsolen-Code direkt auf RDNA2“ (`docs/NATIVE-ISA.md`), nur RX 6600 XT. Push nur auf diese
  beiden Zweige; Releases `xmem-v…-test.N` bzw. `6600xt-v…-test.N`, immer Pre-Release; Backup je Zweig nach
  `elkarbeenus/test` (`HEAD:xmem` bzw. `HEAD:6600xt`). xmem-Fixes regelmäßig nach 6600xt holen, nichts von 6600xt
  nach xmem, bis der Prototyp bewiesen ist (dann per Schalter, nur RDNA2). 6600xt baut
  `Leonuesen-6600xt-x86_64.AppImage` (eigene Datei neben der normalen im Spielordner, eigener Cache `cache-6600xt`),
  erkannt an `packaging/appimage/LINE`.
