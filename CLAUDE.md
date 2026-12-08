# Hinweis für Claude-Sitzungen (Zweig `next`)

**Dieser Zweig ist die Linie `next` (ab 08.12.2026, Besitzer: „Übernehme Leonüsen Next … das nehmen wir für die
Zukunft“):** der neue `main` von lobomfz/VIctory-xmem (Tim van Oudheusden, goldfishdev; eigene Geschichte, nicht
verwandt mit `xmem`) plus unser Paket (Launcher, Startfenster, AppImage, Workflow). Stand und Regeln dieser Linie:
`docs/LEONUESEN-NEXT.md` (zuerst lesen), dazu `docs/HANDOVER.md` (Geschichte der xmem-Linie, Arbeitsweise, Regeln).
Push auf `next`, Releases `next-vX.Y.Z-test.N` per `gh workflow run xmem-appimage.yml --ref next -f release_tag=…`,
Backup `git push -f https://github.com/elkarbeenus/test HEAD:next`. Upstream-Updates: `git fetch
https://github.com/lobomfz/VIctory-xmem +main:refs/remotes/xm/main`, dann mergen (gleiche Geschichte).

Lies danach `docs/HANDOVER.md`: Ziele des Besitzers, Arbeitsweise, Regeln, Bauen und Veröffentlichen, Stand,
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
