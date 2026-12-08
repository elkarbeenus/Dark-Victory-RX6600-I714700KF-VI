#!/usr/bin/env bash
# larp (larpcity/larp v1.2.6-linux-rc.2) without umu: plain Steam Proton, everything beside this script.
# Usage: ./start.sh [extra larp args]   e.g. ./start.sh --console series-s   (8 GB cards; the 9070 runs series-x, the default)
# GAME=/path/to/game_scarlett_master.exe  (default: ../files or ../../files)
# PROTONPATH=/path/to/Proton             (default: Proton - Experimental)
# PREFIX=...  Wine prefix; must be on a Linux file system (exFAT cannot hold its symlinks). Default ~/.local/share/leonuesen/larp
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd -P)"
# The larp package: this script inside it (Larp/leonuesen/), the FULL zip unpacked beside it (Larp/), or LARP_DIR=...
if [[ -z "${LARP_DIR:-}" ]]; then
  if [[ -f "$here/../bin/larp.exe" ]]; then LARP_DIR="$(cd "$here/.." && pwd -P)"; else LARP_DIR="$here/Larp"; fi
fi
win() { local p; p="$(readlink -f "$1")"; printf 'Z:%s' "${p//\//\\}"; }
if [[ -z "${GAME:-}" ]]; then for g in "$here/../files" "$here/../../files"; do [[ -f "$g/game_scarlett_master.exe" ]] && GAME="$g/game_scarlett_master.exe" && break; done; fi
GAME="${GAME:-$here/../files/game_scarlett_master.exe}"
[[ -f "$GAME" ]] || { echo "game not found: $GAME (set GAME=...)" >&2; exit 1; }
mkdir -p "$here/home/data" "$here/home/cache"
export WINEPREFIX="${PREFIX:-$HOME/.local/share/leonuesen/larp}"
export PROTONPATH="${PROTONPATH:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental}"
export WINEDLLOVERRIDES="dxgi=n,b"
export LARP_CACHE_DIR="$(win "$here/home/cache")" LARP_DATA_DIR="$(win "$here/home/data")"
export LARP_SHADER_REPLACE="${LARP_SHADER_REPLACE:-$(win "$LARP_DIR/bin/shader-replace")}"
export LARP_FSR_PATH="$(win "$LARP_DIR/bin/fsr")" LARP_UPSCALER="${LARP_UPSCALER:-fsr}" LARP_UPSCALER_SCALE="${LARP_UPSCALER_SCALE:-balanced}"
export AMD_VULKAN_ICD=RADV LARP_AMD_GLASS_PREPASS=1 VKD3D_CONFIG="${VKD3D_CONFIG:-pipeline_library_app_cache}"
export LARP_FRAME_RATE="${LARP_FRAME_RATE:-60}" LARP_DSTORAGE_WORKERS="${LARP_DSTORAGE_WORKERS:-10}" LARP_DSTORAGE_STAGING_MB=128 LARP_DSTORAGE_CACHE_GB=64
export LARP_PERF_OVERLAY="${LARP_PERF_OVERLAY:-small}"
log="$(win "$here/home/play.log")"
printf '@echo off\r\n"%s" run "%s" --execute %s > "%s" 2>&1\r\necho [larp exited with code %%ERRORLEVEL%%] >> "%s"\r\n' \
  "$(win "$LARP_DIR/bin/larp.exe")" "$(win "$GAME")" "$*" "$log" "$log" > "$here/home/cache/start.cmd"
exec "$here/shim/umu-run" cmd /c "$(win "$here/home/cache/start.cmd")"
