#!/usr/bin/env bash
# Packs Leonuesen-larp-x86_64.AppImage from an unpacked larp package.
#   leonuesen/appimage/build.sh <Larp dir (with bin/larp.exe)> <version> [out-dir]
# Needs appimagetool on PATH or APPIMAGETOOL=<path>. LAUNCHER=<path>: the window (leonuesen-launcher,
# built from leonuesen/launcher); without it the AppImage has only the kdialog menu.
set -euo pipefail
larp="$1"; version="$2"; out="${3:-.}"
here="$(cd "$(dirname "$0")" && pwd)"
test -f "$larp/bin/larp.exe"
dir="$(mktemp -d)/Leonuesen-larp.AppDir"
mkdir -p "$dir/larp" "$dir/leonuesen" "$dir/profiles"
cp "$here/AppRun" "$dir/AppRun"; chmod +x "$dir/AppRun"
if [[ -n "${LAUNCHER:-}" ]]; then install -m 755 "$LAUNCHER" "$dir/leonuesen-launcher"; fi
cp "$here"/profiles/*.env "$here"/profiles/*.ini "$dir/profiles/"
cp "$here/../sum.sh" "$here/../HANDOVER.md" "$dir/leonuesen/"
cp -r "$larp/." "$dir/larp/"
rm -rf "$dir/larp/leonuesen"
echo "$version" > "$dir/VERSION"
cat >"$dir/leonuesen-larp.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Leonuesen larp
Comment=Runs an Xbox Series title with larp through Proton
Exec=AppRun
Icon=leonuesen-larp
Terminal=false
Categories=Game;
DESKTOP
cat >"$dir/leonuesen-larp.svg" <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#3cd2ff"/>
      <stop offset="1" stop-color="#7a3cff"/>
    </linearGradient>
  </defs>
  <rect width="256" height="256" rx="48" fill="#14121c"/>
  <circle cx="128" cy="128" r="84" fill="none" stroke="url(#g)" stroke-width="14"/>
  <path d="M96 76 v104 h68" fill="none" stroke="#ffffff" stroke-width="22" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
SVG
ln -s leonuesen-larp.svg "$dir/.DirIcon"
mkdir -p "$out"
ARCH=x86_64 "${APPIMAGETOOL:-appimagetool}" --no-appstream "$dir" "$out/Leonuesen-larp-x86_64.AppImage"
