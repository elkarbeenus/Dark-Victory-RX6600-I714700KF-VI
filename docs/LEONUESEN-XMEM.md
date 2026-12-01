# Leonuesen xmem line (branch `xmem`)

This branch is **VIctory-xmem** by lobomfz and its contributors
(https://github.com/lobomfz/VIctory-xmem, imported unchanged at `37bb30f`, 30.11.2026),
packed with the Leonuesen launcher into one AppImage for **SteamOS**:

- `victory.exe` built from this tree (as xmem's `build.sh`: `-C target-cpu=x86-64-v3`)
- **RADV from Mesa 26.3.1 with xmem's `patches/mesa.patch`**: the title's memory mapped into
  the card as the console shares it, so it is not copied back and forth every frame. Carried in
  the AppImage and given to the Vulkan loader with `VK_DRIVER_FILES`; the system's Mesa is not
  touched (`packaging/mesa/build-radv.sh`)
- **vkd3d-proton `71cae091` with xmem's two patches** (`d3d12.dll`, `d3d12core.dll`), DXVK 3.1.1's
  `dxgi.dll` and Microsoft's DXC, beside `victory.exe`, overridden native
- Proton Experimental from Steam, with the view-tree wineserver the Leonuesen launcher already
  builds (`packaging/wineserver`)
- Prefix and caches of its own (`~/.local/share/leonuesen/prefix-xmem`, `cache-xmem`); saves,
  settings and the game folder are shared with the Dark line

Releases are **pre-releases** named `xmem-vX.Y.Z-test.N`, built from the branch
`xmem-release/<tag>` (`.github/workflows/xmem-appimage.yml`). The normal Leonuesen AppImage never
offers them; the xmem AppImage updates only from them.

Settings of this line (from xmem's `run.sh`, changed for an RX 6600 XT): ray tracing off
(`VICTORY_BVH_BUILDER=1` turns it on), 1920x1080 output (`VICTORY_OUTPUT`), borderless fullscreen
with `LEONUESEN_FULLSCREEN=1`. **Resizable BAR** should be on: without it the title's memory stays
in RAM and the card reads it over the bus.

## Deutsch

Dieser Zweig ist **VIctory-xmem** von lobomfz und Mitwirkenden, unverändert übernommen, und mit
dem Leonuesen-Launcher zu einem AppImage für **SteamOS** gepackt: gepatchter RADV (Mesa 26.3.1)
im AppImage, gepatchtes vkd3d-proton, eigenes Prefix und eigene Caches, Spielstände und
Einstellungen geteilt. Releases sind Vorabversionen (`xmem-v…-test.N`), die der normale
Updater nie anbietet. Resizable BAR im BIOS einschalten.

License: GPL-3.0-or-later, as VIctory and VIctory-xmem. Credits: see `README.md` (xmem's own).
