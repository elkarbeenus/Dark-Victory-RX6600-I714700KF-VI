# wineserver with a view tree / wineserver mit Ansichtsbaum

**English.** The title maps and unmaps memory views by the thousand each
frame. Proton's wineserver keeps each process's views in a list and walks it
on every `map_view` and `unmap_view`, so under Proton the frames took
seconds while the GPU waited ([Wine bug 60868](https://bugs.winehq.org/show_bug.cgi?id=60868)).
The change keeps the list and adds a red-black tree by base address,
so each lookup is a search instead of a walk. It changes only `server/` and
not the protocol between Wine and the wineserver.

- Patch: ajsem1337, based on a version by neonbyte1, proposed as
  [CachyOS/wine-cachyos#50](https://github.com/CachyOS/wine-cachyos/pull/50)
  (commit `fd66dbc`); the workflow fetches that commit and applies its diff of `server/`, unchanged (the AppImage carries the applied diff as `lib/wineserver/view-tree.patch`).
- Built by the AppImage workflow (job `wineserver`) from
  [ValveSoftware/wine](https://github.com/ValveSoftware/wine), the Wine of
  Proton Experimental at the commit pinned in the workflow, with
  `tools/make_requests`, `make_vulkan` and `tools/make_specfiles` run as Proton's own build runs them.
- Used by the launcher through a copy of the Proton folder made of hard
  links; it is checked once per Proton version and Proton's own wineserver
  is kept when the two do not fit. `LEONUESEN_STOCK_WINESERVER=1` keeps
  Proton's own.
- Licence: Wine is LGPL-2.1-or-later; the source is the pinned commit plus
  that change.

**Deutsch.** Der Titel blendet pro Frame tausende Speicheransichten ein und
aus. Der wineserver von Proton hält die Ansichten jedes Prozesses in einer
Liste und geht sie bei jedem `map_view` und `unmap_view` ganz durch; unter
Proton dauerten die Frames darum Sekunden, während die GPU wartete
([Wine-Bug 60868](https://bugs.winehq.org/show_bug.cgi?id=60868)).
Die Änderung behält die Liste und fügt einen Rot-Schwarz-Baum nach
Basisadresse hinzu, sodass jede Suche ein Nachschlagen statt eines
Durchlaufs ist. Er ändert nur `server/` und nicht das Protokoll zwischen
Wine und dem wineserver.

- Patch: ajsem1337, nach einer Fassung von neonbyte1, vorgeschlagen als
  [CachyOS/wine-cachyos#50](https://github.com/CachyOS/wine-cachyos/pull/50)
  (Commit `fd66dbc`); der Workflow holt diesen Commit und wendet seinen Diff von `server/` unverändert an (das AppImage enthält den angewendeten Diff als `lib/wineserver/view-tree.patch`).
- Gebaut vom AppImage-Workflow (Job `wineserver`) aus
  [ValveSoftware/wine](https://github.com/ValveSoftware/wine), dem Wine von
  Proton Experimental beim im Workflow festgelegten Commit, mit
  `tools/make_requests`, `make_vulkan` und `tools/make_specfiles` so ausgeführt, wie Protons eigener Build es tut.
- Der Launcher nutzt ihn über eine Kopie des Proton-Ordners aus harten
  Links; er wird einmal pro Proton-Version geprüft, und wenn beide nicht
  zusammenpassen, bleibt Protons eigener wineserver.
  `LEONUESEN_STOCK_WINESERVER=1` behält Protons eigenen.
- Lizenz: Wine steht unter LGPL-2.1-or-later; die Quelle ist der
  festgelegte Commit plus diese Änderung.
