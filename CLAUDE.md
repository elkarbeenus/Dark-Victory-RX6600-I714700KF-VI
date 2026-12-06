# Hinweis für Claude-Sitzungen (Zweig `xmem`)

Lies zuerst `docs/HANDOVER.md`: Ziele des Besitzers, Arbeitsweise, Regeln, Bauen und Veröffentlichen, Stand,
Messwerte, offene Punkte und Plan der xmem-Linie. Die Versionsliste steht in `docs/LEONUESEN-XMEM.md`.

- Antworte dem Besitzer auf Deutsch, kurz und locker.
- Pflege `docs/HANDOVER.md` und `docs/LEONUESEN-XMEM.md` bei jeder Änderung mit und sichere danach nach
  `elkarbeenus/test` (`git push -f https://github.com/elkarbeenus/test HEAD:xmem`).
- Releases nur als Pre-Release per `gh workflow run xmem-appimage.yml --ref xmem -f release_tag=xmem-vX.Y.Z-test.N`.
