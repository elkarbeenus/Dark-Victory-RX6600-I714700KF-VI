#!/usr/bin/env bash
# Packs Leonuesen-xmem-x86_64.AppImage from VIctory-xmem's victory.exe.
#   packaging/appimage/build.sh <victory.exe> <version> [out-dir] [victory-diag.exe]
# Needs appimagetool on PATH or APPIMAGETOOL=<path>.
set -euo pipefail
exe="$1"; version="$2"; out="${3:-.}"; diag="${4:-}"
here="$(cd "$(dirname "$0")" && pwd)"
dir="$(mktemp -d)/Leonuesen.AppDir"
mkdir -p "$dir/bin"
cp "$here/AppRun.sh" "$dir/AppRun"
chmod +x "$dir/AppRun"
cat >"$dir/leonuesen.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Leonuesen xmem
Comment=Runs an Xbox Series title through Proton
Exec=AppRun
Icon=leonuesen
Terminal=false
Categories=Game;
DESKTOP
cat >"$dir/leonuesen.svg" <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ff5f8f"/>
      <stop offset="1" stop-color="#7a3cff"/>
    </linearGradient>
  </defs>
  <rect width="256" height="256" rx="48" fill="#14121c"/>
  <circle cx="128" cy="128" r="84" fill="none" stroke="url(#g)" stroke-width="14"/>
  <path d="M96 76 v104 h68" fill="none" stroke="#ffffff" stroke-width="22" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
SVG
cp "$exe" "$dir/bin/victory.exe"
# The diagnostics build (frame capture), for the launcher's --capture.
if [[ -n "$diag" ]]; then
	cp "$diag" "$dir/bin/victory-diag.exe"
fi
# Microsoft's shader compiler (Windows SDK redistributable), if the
# Windows job found it: beside victory.exe, where Wine looks first.
if [[ -f "$(dirname "$exe")/d3dcompiler_47.dll" ]]; then
	cp "$(dirname "$exe")/d3dcompiler_47.dll" "$dir/bin/d3dcompiler_47.dll"
fi
# xmem: vkd3d-proton built with its patches (d3d12.dll, d3d12core.dll),
# DXVK's dxgi.dll and Microsoft's DXC (dxcompiler.dll, dxil.dll), beside
# victory.exe, where Wine looks first (the launcher overrides them native).
for f in d3d12.dll d3d12core.dll VKD3D.info; do
	[[ -f "${VKD3D_DIR:-/nonexistent}/$f" ]] && cp "$VKD3D_DIR/$f" "$dir/bin/$f"
done
[[ -f "${DXGI_DLL:-/nonexistent}" ]] && cp "$DXGI_DLL" "$dir/bin/dxgi.dll"
if [[ -d "${DXC_DIR:-/nonexistent}" ]]; then
	mkdir -p "$dir/bin/dxc"
	cp "$DXC_DIR"/dxcompiler.dll "$DXC_DIR"/dxil.dll "$dir/bin/dxc/"
fi
# FidelityFX (the SDK's signed upscaler and frame generation DLLs).
if [[ -d "${FIDELITYFX_DIR:-/nonexistent}" ]]; then
	mkdir -p "$dir/bin/fidelityfx"
	cp "$FIDELITYFX_DIR"/amd_fidelityfx_*.dll "$dir/bin/fidelityfx/"
	# The patched FSR 3 frame-generation passes (screen-edge fade, player-
	# vehicle correction), looked for beside the frame-generation DLL.
	for d in fg-edge fg-vehicle; do
		[[ -d "$FIDELITYFX_DIR/$d" ]] && cp -r "$FIDELITYFX_DIR/$d" "$dir/bin/fidelityfx/"
	done
fi
# The in-game menu's definitions (xmem's run.conf.default).
root="$(cd "$(dirname "$0")/../.." && pwd)"
if [[ -f "$root/run.conf.default" ]]; then
	mkdir -p "$dir/share/xmem"
	cp "$root/run.conf.default" "$dir/share/xmem/run.conf.default"
fi
# What the prepared pipelines depend on (test.12): the translator's source,
# the layer's pipeline and shader cache code, the RADV and vkd3d-proton
# binaries. Another key means a release remakes the pipelines; the updater
# says so before it updates.
pipeline_key() {
	{
		git -C "$root" rev-parse HEAD:crates/victory-shader HEAD:crates/victory-gpu/src/pipeline HEAD:crates/victory-gpu/src/shader_cache.rs 2>/dev/null || echo "no-git"
		sha256sum "${MESA_DIR:-/nonexistent}/lib/libvulkan_radeon.so" "${VKD3D_DIR:-/nonexistent}/d3d12.dll" "${VKD3D_DIR:-/nonexistent}/d3d12core.dll" 2>/dev/null | cut -d' ' -f1
	} | sha256sum | cut -c1-16
}
mkdir -p "$dir/share/leonuesen"
pipeline_key >"$dir/share/leonuesen/pipelines.key"
echo "pipelines key: $(cat "$dir/share/leonuesen/pipelines.key")"
mkdir -p "$out" && cp "$dir/share/leonuesen/pipelines.key" "$out/pipelines.key"
if [[ -d "$root/presets" ]]; then
	mkdir -p "$dir/share/xmem/presets"
	cp "$root/presets/"*.conf "$dir/share/xmem/presets/"
fi
for f in d3d12.dll d3d12core.dll dxgi.dll dxc/dxcompiler.dll dxc/dxil.dll; do
	[[ -f "$dir/bin/$f" ]] || { echo "error: $f missing for the xmem line" >&2; exit 1; }
done
[[ -f "${MESA_DIR:-/nonexistent}/share/vulkan/icd.d/radeon_icd.x86_64.json" ]] || { echo "error: the patched RADV is missing (MESA_DIR)" >&2; exit 1; }
# Proton's wineserver with the view tree (packaging/wineserver), if the
# workflow built it; the launcher uses it only where it fits the Proton.
# (-f, not -x: an artifact comes back without its modes.)
if [[ -n "${WINESERVER_DIR:-}" && -f "$WINESERVER_DIR/wineserver" ]]; then
	mkdir -p "$dir/lib/wineserver"
	cp "$WINESERVER_DIR"/wineserver "$WINESERVER_DIR"/wineserver.info "$dir/lib/wineserver/"
	cp "$WINESERVER_DIR"/view-tree.patch "$WINESERVER_DIR"/README.md "$dir/lib/wineserver/" 2>/dev/null || true
	chmod 755 "$dir/lib/wineserver/wineserver"
	echo "wineserver: $(cat "$dir/lib/wineserver/wineserver.info")"
elif [[ -n "${WINESERVER_DIR:-}" ]]; then
	echo "warning: no wineserver in $WINESERVER_DIR; packed without it" >&2
fi
# The settings menu's window (packaging/menu), if the workflow built it;
# without it the launcher's menu is a kdialog or zenity list.
if [[ -n "${MENU_BIN:-}" && -f "$MENU_BIN" ]]; then
	cp "$MENU_BIN" "$dir/bin/leonuesen-menu"
	chmod 755 "$dir/bin/leonuesen-menu"
	echo "menu: $(du -h "$dir/bin/leonuesen-menu" | cut -f1)"
elif [[ -n "${MENU_BIN:-}" ]]; then
	echo "warning: no menu at $MENU_BIN; packed without it" >&2
fi
# RADV from a newer Mesa (packaging/mesa), if the workflow built it; the
# launcher points the Vulkan loader at it (LEONUESEN_SYSTEM_MESA=1: the
# system's driver).
if [[ -n "${MESA_DIR:-}" && -f "$MESA_DIR/share/vulkan/icd.d/radeon_icd.x86_64.json" ]]; then
	mkdir -p "$dir/lib/mesa"
	cp -r "$MESA_DIR"/. "$dir/lib/mesa/"
	chmod 755 "$dir/lib/mesa/lib/"*
	echo "mesa: $(head -n 1 "$dir/lib/mesa/MESA.info" 2>/dev/null)"
elif [[ -n "${MESA_DIR:-}" ]]; then
	echo "warning: no RADV in $MESA_DIR; packed without it" >&2
fi
mkdir -p "$dir/lib"
# The repository the AppImage updates from: where it is built
# (GITHUB_REPOSITORY in the workflow), else the Dark fork.
echo "${GITHUB_REPOSITORY:-elkarbeenus/Dark-Victory-RX6600-I714700KF-VI}" >"$dir/lib/REPO"
echo "update source: $(cat "$dir/lib/REPO")"
echo "$version" >"$dir/VERSION"
cp "$here/../../LICENSE" "$dir/LICENSE"
# The line (07.12.2026): xmem, or 6600xt (the RDNA2 prototype branch, which
# carries packaging/appimage/LINE): its own file name and caches.
line="$(head -n 1 "$here/LINE" 2>/dev/null || echo xmem)"
echo "$line" >"$dir/LINE"
mkdir -p "$out"
ARCH=x86_64 "${APPIMAGETOOL:-appimagetool}" --no-appstream "$dir" "$out/Leonuesen-$line-x86_64.AppImage"
(cd "$out" && sha256sum "Leonuesen-$line-x86_64.AppImage" >"Leonuesen-$line-x86_64.AppImage.sha256")
echo "built $out/Leonuesen-$line-x86_64.AppImage ($version)"
