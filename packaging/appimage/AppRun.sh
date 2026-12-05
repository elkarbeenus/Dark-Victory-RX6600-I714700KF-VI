#!/usr/bin/env bash
# Leonuesen launcher for Linux / SteamOS.
#
# Runs the Windows build (victory.exe) through Proton. On every start it
#   1. writes a master log of everything it does (system, Proton, commands,
#      the program's own output, crashes) to ~/.local/share/leonuesen/logs,
#   2. checks the user's own GitHub releases for a newer AppImage and offers
#      the update (download, SHA-256 check, replace, restart),
#   3. shows the start window (bin/leonuesen-menu --launcher): the game
#      folder, the shader cache, the update if there is one, the settings,
#      and "Spielen" or "Messen" (a measuring run); without a display, or if
#      the window does not start, the dialogs and the terminal as before,
#   4. asks once for the game folder and the title's executable,
#   5. builds the shader cache and the compute pipelines ahead of time after
#      an update or when the game files changed (its progress in a window),
#   6. starts the title; F1 in its window opens the settings menu (a window
#      of its own, kdialog or zenity as a fallback) over the running game,
#      with restart and quit.
#
# Commands: (none) | --setup | --prebuild | --run | --capture | --diag |
#           --update | --report | --log | --version | --help
#   --capture runs the diagnostics build, which saves frames 1, 2, 4, 8 ...
#   as PNG (half size) into the log folder;
#   --diag runs the diagnostics build with the card's time per kind of pass
#   in the log (VICTORY_PASS_TIMING=1), for finding where a frame goes;
#   --report packs them in.
# Environment: LEONUESEN_NO_UPDATE=1, LEONUESEN_DEBUG=1, LEONUESEN_PROTON=<path
#              to a proton script or a wine binary>, LEONUESEN_PROTON_LOG=1,
#              LEONUESEN_NO_TERMINAL=1, LEONUESEN_TERMINAL=1 (a terminal
#              window beside the start window), LEONUESEN_NO_LAUNCHER=1 (no
#              start window), LEONUESEN_REPO=<owner/repo>,
#              LEONUESEN_CONSOLE=series-x|series-s (default: series-s, the
#              fork's validated profile), LEONUESEN_FIDELITYFX=<folder with the PC
#              FidelityFX SDK signedbin; default: the data folder's
#              fidelityfx/>, LEONUESEN_FRAMEGEN=1 (FidelityFX frame generation),
#              LEONUESEN_STOCK_WINESERVER=1 (Proton's own wineserver instead of
#              the bundled view-tree one), LEONUESEN_FULLSCREEN=1 (borderless
#              fullscreen; default: a window of at most 1600x900, the picture
#              still 1920x1080), LEONUESEN_HUD=1 (MangoHud's frame-rate overlay,
#              if installed), VICTORY_FPS=1 (the layer's own frame rate and
#              frame time over the picture; F1 switches it while the game
#              runs), LEONUESEN_WARM_ALL=1 (make every pipeline the
#              title created before the start, not only those drawn with),
#              LEONUESEN_BUFFERS=card|copies|ps1 (where the card reads the
#              title's memory from: copies taken when a submission is made,
#              those from 64 KiB on the card, the default; the same copies
#              all in the PC's memory; or play.ps1's title memory in place),
#              LEONUESEN_ASYNC_PRESENT=1 (play.ps1's present copy as a flight)

set -u

HERE="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
APP="Leonuesen"
# The repository whose releases update this AppImage: the one it was built
# in (lib/REPO, written by build.sh), else the Dark fork.
REPO="${LEONUESEN_REPO:-$(head -n 1 "$HERE/lib/REPO" 2>/dev/null || true)}"
REPO="${REPO:-elkarbeenus/Dark-Victory-RX6600-I714700KF-VI}"
ASSET="Leonuesen-Dark-x86_64.AppImage"
VERSION="$(cat "$HERE/VERSION" 2>/dev/null || echo v0.0.0-dev)"
EXE="$HERE/bin/victory.exe"
DIAG_EXE="$HERE/bin/victory-diag.exe"

CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/leonuesen"
DATA_ROOT="${XDG_DATA_HOME:-$HOME/.local/share}/leonuesen"
CONF="$CONFIG_DIR/launcher.conf"
LOG_DIR="$DATA_ROOT/logs"
PREFIX="$DATA_ROOT/prefix"
# The Dark line keeps caches of its own: the other lines' translators and
# pipeline libraries are not this one's.
CACHE="$DATA_ROOT/cache-dark"
SAVES="$DATA_ROOT/data"
STAMP="$CACHE/shaders.stamp"

# ---------------------------------------------------------------------------
# Version comparison (kept free of side effects so the tests can source it).
# Tags: v1.2.3 (release), v1.2.3-test.4 (test build of 1.2.3, older than the
# release), anything else (a local dev build) counts as the oldest of its base.

version_key() {
	local v="${1#v}" base rest test=0 kind=2
	base="${v%%[-+ ]*}"
	rest="${v#"$base"}"
	if [[ "$rest" =~ ^-test\.([0-9]+)$ ]]; then
		kind=1
		test="${BASH_REMATCH[1]}"
	elif [[ -n "$rest" ]]; then
		kind=0
	fi
	[[ "$base" =~ ^[0-9]+(\.[0-9]+){0,2}$ ]] || base=0
	local IFS=.
	read -r ma mi pa <<<"$base"
	printf '%05d%05d%05d%d%05d\n' "$((10#${ma:-0}))" "$((10#${mi:-0}))" "$((10#${pa:-0}))" "$kind" "$((10#$test))"
}

# True when $2 is newer than $1.
version_newer() {
	[[ "$(version_key "$2")" > "$(version_key "$1")" ]]
}

# "v0.3.3-test.7" -> "v0.3.3 test 7"
version_label() {
	local v="$1"
	if [[ "$v" =~ ^(v[0-9.]+)-test\.([0-9]+)$ ]]; then
		echo "${BASH_REMATCH[1]} test ${BASH_REMATCH[2]}"
	else
		echo "$v"
	fi
}

# The title maps and unmaps memory views by the thousand each frame, and
# Proton's wineserver walks a list of all of them on every such call (Wine
# bug 60868), so frames took seconds under Proton. The AppImage carries a
# wineserver built from the Wine of Proton Experimental that keeps the views
# in a tree as well (packaging/wineserver). Proton's wine starts the
# wineserver that lies beside it, so the launcher keeps a copy of the Proton
# folder made of hard links (no extra space) with that wineserver in it, and
# checks once per Proton version that the two speak the same protocol;
# otherwise, and when no hard links can be made there, Proton's own stays.
# LEONUESEN_STOCK_WINESERVER=1 keeps Proton's own. (Above the source-only
# line, so that test_launcher.sh reaches it; setup_proton calls it.)
view_tree_server() {
	local ws="$HERE/lib/wineserver/wineserver"
	if [[ -n "${LEONUESEN_STOCK_WINESERVER:-}" ]]; then
		log "wineserver: Proton's own (LEONUESEN_STOCK_WINESERVER is set)"
		return 0
	fi
	if [[ ! -x "$ws" ]]; then
		log "wineserver: Proton's own (none in the AppImage)"
		return 0
	fi
	if [[ "$PROTON" != */proton ]]; then
		log "wineserver: the one beside $PROTON (not a Proton folder)"
		return 0
	fi
	local src name base shadow stamp want check rc=0
	src="$(dirname "$(readlink -f "$PROTON")")"
	name="$(basename "$src")"
	base="$DATA_ROOT/proton-viewtree"
	shadow="$base/${name//[^A-Za-z0-9._-]/_}"
	stamp="$shadow.stamp"
	check="$LOG_DIR/wineserver-check.log"
	want="$(head -n 1 "$src/version" 2>/dev/null) | $(sha256sum "$ws" | cut -c1-16) | $src"
	if [[ ! -f "$stamp" || "$(head -n 1 "$stamp")" != "$want" ]]; then
		rm -f "$stamp"
		[[ "$shadow" == "$base/"?* ]] && rm -rf "$shadow"
		mkdir -p "$base"
		if ! cp -al "$src" "$shadow" 2>/dev/null; then
			rm -rf "$shadow"
			log "wineserver: Proton's own (no hard-link copy of $src possible from $base, e.g. another drive)"
			return 0
		fi
		rm -f "$shadow/files/bin/wineserver"
		if ! cp "$ws" "$shadow/files/bin/wineserver" || ! chmod 755 "$shadow/files/bin/wineserver"; then
			log "wineserver: Proton's own (could not place the view-tree wineserver)"
			return 0
		fi
		log "wineserver: checking the view-tree wineserver against this Proton (once per Proton version), log: $check"
		# A wineserver still running for this prefix would answer the check
		# in its place: wait for it to end first.
		timeout 30 "$src/files/bin/wineserver" -w 2>/dev/null
		timeout 300 "$shadow/proton" runinprefix cmd.exe /c exit 0 >"$check" 2>&1 || rc=$?
		if grep -q "version mismatch" "$check"; then
			printf '%s\nmismatch\n' "$want" >"$stamp"
		elif [[ $rc == 0 ]]; then
			printf '%s\nok\n' "$want" >"$stamp"
		else
			log "wineserver: Proton's own this time (the check ended with $rc; it runs again on the next start)"
			return 0
		fi
	fi
	if [[ "$(sed -n 2p "$stamp")" == ok ]]; then
		RUN_PROTON="$shadow/proton"
		log "wineserver: view tree ($(cat "$HERE/lib/wineserver/wineserver.info" 2>/dev/null)), through $RUN_PROTON"
	else
		log "wineserver: Proton's own (the bundled one speaks another protocol than this Proton; see $check)"
	fi
}

[[ "${LEONUESEN_SOURCE_ONLY:-}" == 1 ]] && return 0

# ---------------------------------------------------------------------------
# Master log

mkdir -p "$CONFIG_DIR" "$LOG_DIR" "$PREFIX" "$CACHE" "$SAVES"
# One file per start: the second and the process id, so two starts in the
# same second never share (and empty) one log.
LOG="$LOG_DIR/master-$(date +%Y%m%d-%H%M%S)-$$.log"
: >"$LOG"
# Held open for the whole run and written through: if the file is deleted or
# replaced meanwhile (it was, twice, with only the run's last lines left),
# nothing is lost, and the end of the run puts it back (`keep_log`).
exec 9>>"$LOG"
LOG_INODE="$(stat -c %i "$LOG" 2>/dev/null)"
ln -sfn "$(basename "$LOG")" "$LOG_DIR/master-latest.log"
# Keep the last 15 logs.
ls -1t "$LOG_DIR"/master-2*.log 2>/dev/null | tail -n +16 | xargs -r rm -f

# Easy to find: next to the AppImage file, a link to the current master log
# and one to the folder with all logs. Drives that cannot hold links (exFAT,
# NTFS) get a copy of the log instead, refreshed when the launcher ends.
NEXT_TO=""
LOG_COPY=""
if [[ -n "${APPIMAGE:-}" && -w "$(dirname "$APPIMAGE")" ]]; then
	NEXT_TO="$(dirname "$APPIMAGE")"
	rm -f "$NEXT_TO/Leonuesen-master.log" 2>/dev/null
	if ! ln -sfn "$LOG" "$NEXT_TO/Leonuesen-master.log" 2>/dev/null; then
		LOG_COPY=1
	fi
	ln -sfn "$LOG_DIR" "$NEXT_TO/Leonuesen-logs" 2>/dev/null || true
fi

# Copies the master log next to the AppImage where links are not possible.
publish_log() {
	keep_log
	[[ -n "$LOG_COPY" && -n "$NEXT_TO" ]] && cp -f "$LOG" "$NEXT_TO/Leonuesen-master.log" 2>/dev/null
	return 0
}

# The master log as written (through the descriptor held open) back at its
# path, if the path no longer holds it.
keep_log() {
	local now
	now="$(stat -c %i "$LOG" 2>/dev/null)"
	if [[ "$now" != "$LOG_INODE" && -r /proc/$$/fd/9 ]]; then
		local note
		note="[$(date +%H:%M:%S)] the master log's file was deleted or replaced during the run (now: ${now:-none}); written back from the copy held open"
		printf '%s\n' "$note" >&9
		cat /proc/$$/fd/9 >"$LOG.tmp" 2>/dev/null && mv -f "$LOG.tmp" "$LOG"
		LOG_INODE="$(stat -c %i "$LOG" 2>/dev/null)"
		exec 9>>"$LOG"
	fi
}

log() { printf '[%s] %s\n' "$(date +%H:%M:%S)" "$*" | tee -a /dev/fd/9 >&2; }
section() { log "===== $* ====="; }
die() {
	log "ERROR: $*"
	publish_log
	ui_error "$*"
	exit 1
}

# Runs a command, its output into the master log (and the terminal), and
# returns its exit code.
logged() {
	log "\$ $*"
	"$@" 2>&1 | while IFS= read -r line; do
		# The program's own log lines arrive through its log file (victory|);
		# their stderr copy is not logged twice.
		if [[ -n "${SKIP_OWN_LINES:-}" && "$line" =~ ^[0-9T:.Z-]+\ +(TRACE|DEBUG|INFO|WARN|ERROR)\ +victory ]]; then continue; fi
		printf '[%s]   %s\n' "$(date +%H:%M:%S)" "$line"
	done | tee -a /dev/fd/9 >&2
	local rc=${PIPESTATUS[0]}
	log "exit code $rc"
	return "$rc"
}

# ---------------------------------------------------------------------------
# Dialogs: kdialog (SteamOS desktop), zenity, or the terminal.

have() { command -v "$1" >/dev/null 2>&1; }

ui_info() {
	log "INFO: $*"
	if have kdialog; then kdialog --title "$APP" --msgbox "$*"
	elif have zenity; then zenity --info --title "$APP" --text "$*"
	fi
}
ui_error() {
	if have kdialog; then kdialog --title "$APP" --error "$*"
	elif have zenity; then zenity --error --title "$APP" --text "$*"
	fi
}
ui_yesno() {
	log "QUESTION: $*"
	local rc
	if have kdialog; then kdialog --title "$APP" --yesno "$*"; rc=$?
	elif have zenity; then zenity --question --title "$APP" --text "$*"; rc=$?
	elif [[ -t 0 ]]; then read -r -p "$* [y/N] " a; [[ "$a" == [yYjJ]* ]]; rc=$?
	else rc=1
	fi
	log "answer: $([[ $rc == 0 ]] && echo yes || echo no)"
	return "$rc"
}
ui_folder() {
	if have kdialog; then kdialog --title "$1" --getexistingdirectory "$HOME"
	elif have zenity; then zenity --file-selection --directory --title "$1"
	else read -r -p "$1: " p; echo "$p"
	fi
}
ui_file() {
	if have kdialog; then kdialog --title "$1" --getopenfilename "$2" "*.exe"
	elif have zenity; then zenity --file-selection --title "$1" --filename "$2/" --file-filter="*.exe"
	else read -r -p "$1: " p; echo "$p"
	fi
}

# Whether the start window can show (the menu program and a display): it shows
# the work and its progress, and no terminal window is opened for it.
# LEONUESEN_NO_LAUNCHER=1: no start window, the dialogs and the terminal as before.
launcher_possible() {
	[[ -z "${LEONUESEN_NO_LAUNCHER:-}" && -x "$HERE/bin/leonuesen-menu" && -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]
}

# Double-clicked from the file manager: show the work in a terminal window so
# progress is visible (it is in the master log either way). Not when the
# start window does that (LEONUESEN_TERMINAL=1: a terminal all the same).
if [[ $# -eq 0 && -z "${LEONUESEN_TERMINAL:-}" ]] && launcher_possible; then
	export LEONUESEN_NO_TERMINAL=1
fi
if [[ ! -t 2 && -z "${LEONUESEN_NO_TERMINAL:-}" && -z "${LEONUESEN_IN_TERMINAL:-}" ]]; then
	for term in konsole gnome-terminal xterm; do
		if have "$term"; then
			export LEONUESEN_IN_TERMINAL=1
			self="${APPIMAGE:-$0}"
			case "$term" in
			konsole) exec konsole --hold -e "$self" "$@" ;;
			gnome-terminal) exec gnome-terminal -- "$self" "$@" ;;
			xterm) exec xterm -hold -e "$self" "$@" ;;
			esac
		fi
	done
fi

# ---------------------------------------------------------------------------
# Settings

GAME_DIR=""
TITLE_EXE=""
PROTON=""
# What runs the title: PROTON, or a copy of it with the view-tree wineserver
# (view_tree_server). Only PROTON is saved in the settings.
RUN_PROTON=""
# shellcheck disable=SC1090
[[ -f "$CONF" ]] && . "$CONF"
[[ -n "${LEONUESEN_PROTON:-}" ]] && PROTON="$LEONUESEN_PROTON"

# The settings the F1 menu changes (menu.conf). One the environment set at
# the start wins until the menu restarts the game.
MENU_CONF="$CONFIG_DIR/menu.conf"
MENU_KEYS=(LEONUESEN_FULLSCREEN LEONUESEN_CONSOLE LEONUESEN_FRAMEGEN VICTORY_AMBIENT LEONUESEN_BUFFERS LEONUESEN_UPSCALER LEONUESEN_UPLOAD VICTORY_SHARPEN VICTORY_AMBIENT_REFLECT VICTORY_FPS LEONUESEN_GRAPHICS LEONUESEN_HUD LEONUESEN_CUSTOM LEONUESEN_LOD LEONUESEN_GRASS LEONUESEN_CULL LEONUESEN_TEXSPEED LEONUESEN_SSRO LEONUESEN_WATER LEONUESEN_ANISO LEONUESEN_FPS_LIMIT LEONUESEN_TITLE_FPS)
# Of those, the ones the running game takes from live.conf (the layer looks
# at VICTORY_LIVE_FILE twice a second): no restart for them.
LIVE_KEYS=(VICTORY_AMBIENT VICTORY_SHARPEN VICTORY_AMBIENT_REFLECT VICTORY_FPS VICTORY_INTERP)
LIVE_CONF="$CONFIG_DIR/live.conf"
MENU_FROM_ENV=" "
for _k in "${MENU_KEYS[@]}"; do [[ -n "${!_k:-}" ]] && MENU_FROM_ENV+="$_k "; done
unset _k

save_conf() {
	{
		echo "# Leonuesen launcher settings"
		printf 'GAME_DIR=%q\n' "$GAME_DIR"
		printf 'TITLE_EXE=%q\n' "$TITLE_EXE"
		printf 'PROTON=%q\n' "$PROTON"
	} >"$CONF"
	log "settings saved to $CONF"
}

# /home/deck/x -> Z:\home\deck\x (Wine maps Z: to /)
winpath() { printf 'Z:%s' "${1//\//\\}"; }

# ---------------------------------------------------------------------------
# System report

system_report() {
	section "Leonuesen $(version_label "$VERSION")"
	log "AppImage: ${APPIMAGE:-not run as AppImage ($HERE)}"
	log "master log: $LOG (launcher process $$, parent $PPID)"
	if [[ -n "$NEXT_TO" && -z "$LOG_COPY" ]]; then
		log "also next to the AppImage: Leonuesen-master.log (link to the current log) and Leonuesen-logs/ (all)"
	elif [[ -n "$NEXT_TO" ]]; then
		log "also next to the AppImage: Leonuesen-master.log (a copy; this drive cannot hold links), written when the launcher ends"
	fi
	log "update source: github.com/$REPO"
	section "System"
	log "kernel: $(uname -srm)"
	[[ -r /etc/os-release ]] && log "os: $(. /etc/os-release; echo "${PRETTY_NAME:-?} (${VERSION_ID:-?})")"
	log "cpu: $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ //') ($(nproc) threads)"
	grep -qw avx2 /proc/cpuinfo && log "cpu: AVX2 yes" || log "cpu: AVX2 NO (required)"
	log "memory: $(awk '/MemTotal/{printf "%.1f GiB", $2/1048576}' /proc/meminfo) total, $(awk '/MemAvailable/{printf "%.1f GiB", $2/1048576}' /proc/meminfo) available"
	log "swap: $(awk '/SwapTotal/{printf "%.1f GiB", $2/1048576}' /proc/meminfo) total, $(awk '/SwapFree/{printf "%.1f GiB", $2/1048576}' /proc/meminfo) free"
	if have lspci; then
		lspci 2>/dev/null | grep -Ei 'vga|3d|display' | while read -r l; do log "gpu: $l"; done
	fi
	local vram vis
	for card in /sys/class/drm/card[0-9]; do
		[[ -r "$card/device/mem_info_vram_total" ]] || continue
		vram=$(cat "$card/device/mem_info_vram_total")
		log "gpu: $(basename "$card") VRAM $(awk -v b="$vram" 'BEGIN{printf "%.1f GiB", b/1073741824}')"
		# Resizable BAR (AMD: Smart Access Memory): with it the CPU writes
		# straight into all of the card's memory, and vkd3d-proton puts
		# upload memory there; without it, 256 MB of the card are visible.
		if [[ -r "$card/device/mem_info_vis_vram_total" ]]; then
			vis=$(cat "$card/device/mem_info_vis_vram_total")
			if ((vis * 10 >= vram * 9)); then
				log "gpu: $(basename "$card") Resizable BAR on (all of the card's memory visible to the CPU)"
			else
				log "gpu: $(basename "$card") Resizable BAR off ($(awk -v b="$vis" 'BEGIN{printf "%.0f MB", b/1048576}') of the card's memory visible to the CPU); turning on Resizable BAR / Smart Access Memory (and Above 4G Decoding) in the BIOS lets the layer's uploads go straight into the card's memory"
			fi
		fi
		# The link to the board (amdgpu: the levels it may use, * the one
		# now) and how the driver picks clocks: much of a frame crosses the
		# bus, and an idle moment between submissions lowers both.
		if [[ -r "$card/device/pp_dpm_pcie" ]]; then
			log "gpu: $(basename "$card") PCIe levels: $(tr '\n' ';' <"$card/device/pp_dpm_pcie" | sed 's/;$//; s/  */ /g')"
		fi
		if [[ -r "$card/device/power_dpm_force_performance_level" ]]; then
			local level
			level=$(cat "$card/device/power_dpm_force_performance_level")
			if [[ "$level" == high ]]; then
				log "gpu: $(basename "$card") clocks: $level"
			else
				log "gpu: $(basename "$card") clocks: $level (until the next boot the card keeps its highest clocks and link with: echo high | sudo tee $card/device/power_dpm_force_performance_level)"
			fi
		fi
	done
	if have vulkaninfo; then
		vulkaninfo --summary 2>/dev/null | grep -E 'apiVersion|driverName|driverInfo|deviceName' | sed 's/^[[:space:]]*//' | while read -r l; do log "vulkan: $l"; done
		if vulkaninfo 2>/dev/null | grep -q VK_EXT_mesh_shader; then log "vulkan: VK_EXT_mesh_shader yes"; else log "vulkan: VK_EXT_mesh_shader NOT found (the world needs mesh shaders)"; fi
	else
		log "vulkan: vulkaninfo not installed (no driver details)"
	fi
	# The bundled RADV (setup_proton) against the system's: the same
	# summary through the driver the title will use.
	local icd="$HERE/lib/mesa/share/vulkan/icd.d/radeon_icd.x86_64.json"
	if have vulkaninfo && [[ -f "$icd" && -z "${LEONUESEN_SYSTEM_MESA:-}" ]]; then
		VK_DRIVER_FILES="$icd" vulkaninfo --summary 2>/dev/null | grep -E 'driverInfo' | sed 's/^[[:space:]]*//' | while read -r l; do log "vulkan (AppImage's RADV): $l"; done
	fi
	# Transparent huge pages: title memory the card reads in place is a
	# userptr buffer, whose pages the kernel walks at every submission of
	# vkd3d-proton's queue thread; with 2 MiB pages that is some 8 times
	# quicker (SlaktarnVI: +10 % frames with a Ryzen 7 5800X). A setting for
	# the whole machine, so the launcher only tells of it.
	if [[ -r /sys/kernel/mm/transparent_hugepage/enabled ]]; then
		local thp
		thp="$(sed -n 's/.*\[\(.*\)\].*/\1/p' /sys/kernel/mm/transparent_hugepage/enabled)"
		if [[ "$thp" == always ]]; then
			log "memory: transparent huge pages always"
		else
			log "memory: transparent huge pages $thp (for every program on this machine until the next boot: echo always | sudo tee /sys/kernel/mm/transparent_hugepage/enabled; measured +10 % frames elsewhere)"
		fi
	fi
	log "disk: $(df -h "$DATA_ROOT" | awk 'NR==2{print $4" free on "$6}')"
}

# ---------------------------------------------------------------------------
# Proton

find_proton() {
	local roots=(
		"$HOME/.steam/steam/steamapps/common"
		"$HOME/.local/share/Steam/steamapps/common"
		"$HOME/.steam/steam/compatibilitytools.d"
		"$HOME/.local/share/Steam/compatibilitytools.d"
		"$HOME/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/common"
	)
	local candidates=()
	for r in "${roots[@]}"; do
		for p in "$r"/*/proton; do [[ -x "$p" ]] && candidates+=("$p"); done
	done
	# Prefer Proton Experimental, then GE-Proton, then the newest by name.
	local best=""
	for p in "${candidates[@]}"; do [[ "$p" == *"Proton - Experimental"* ]] && best="$p"; done
	if [[ -z "$best" ]]; then
		best="$(printf '%s\n' "${candidates[@]}" | grep -i 'GE-Proton' | sort -V | tail -1)"
	fi
	[[ -z "$best" ]] && best="$(printf '%s\n' "${candidates[@]}" | sort -V | tail -1)"
	if [[ -z "$best" ]] && have wine; then best="$(command -v wine)"; fi
	echo "$best"
}

setup_proton() {
	section "Proton"
	if [[ -z "$PROTON" || ! -x "$PROTON" ]]; then
		PROTON="$(find_proton)"
		[[ -z "$PROTON" ]] && die "Kein Proton gefunden. Bitte Proton (z. B. Proton Experimental) in Steam installieren. / No Proton found; install Proton (e.g. Proton Experimental) in Steam."
		save_conf
	fi
	log "using: $PROTON"
	[[ -r "$(dirname "$PROTON")/version" ]] && log "version: $(cat "$(dirname "$PROTON")/version")"
	export STEAM_COMPAT_DATA_PATH="$PREFIX"
	local client
	for client in "$HOME/.steam/steam" "$HOME/.local/share/Steam"; do
		[[ -d "$client" ]] && { export STEAM_COMPAT_CLIENT_INSTALL_PATH="$client"; break; }
	done
	export STEAM_COMPAT_CLIENT_INSTALL_PATH="${STEAM_COMPAT_CLIENT_INSTALL_PATH:-$HOME/.steam/steam}"
	export WINEPREFIX="$PREFIX/pfx"
	if [[ -n "${LEONUESEN_PROTON_LOG:-}" ]]; then
		export PROTON_LOG=1 PROTON_LOG_DIR="$LOG_DIR"
		log "Proton's own log goes to $LOG_DIR/steam-*.log"
	fi
	log "prefix: $PREFIX"
	# vkd3d-proton keeps its pipeline cache in the working folder unless told.
	mkdir -p "$CACHE/vkd3d"
	export VKD3D_SHADER_CACHE_PATH
	VKD3D_SHADER_CACHE_PATH="$(winpath "$CACHE/vkd3d")"
	cd "$DATA_ROOT" || true
	log "vkd3d-proton cache: $CACHE/vkd3d"
	# RADV keeps the pipelines it compiled in Mesa's disk cache, which holds
	# 1 GiB unless told otherwise and drops the oldest beyond that; the
	# title's tens of thousands of pipelines can fill more, and what was
	# dropped is compiled again at the next start. A cache of its own here,
	# up to 16 GiB (MESA_SHADER_CACHE_DIR / MESA_SHADER_CACHE_MAX_SIZE win).
	mkdir -p "$CACHE/mesa"
	export MESA_SHADER_CACHE_DIR="${MESA_SHADER_CACHE_DIR:-$CACHE/mesa}"
	export MESA_SHADER_CACHE_MAX_SIZE="${MESA_SHADER_CACHE_MAX_SIZE:-16G}"
	log "Mesa shader cache: $MESA_SHADER_CACHE_DIR (up to $MESA_SHADER_CACHE_MAX_SIZE)"
	# RADV from Mesa 26.3.1, carried in the AppImage (packaging/mesa): a
	# newer driver than SteamOS 3.9's 26.2, measured 30 % more frames on a
	# CPU-bound Ryzen 7 5800X (SlaktarnVI). LEONUESEN_SYSTEM_MESA=1, or a
	# VK_DRIVER_FILES / VK_ICD_FILENAMES of one's own: the system's driver.
	local icd="$HERE/lib/mesa/share/vulkan/icd.d/radeon_icd.x86_64.json"
	if [[ -n "${LEONUESEN_SYSTEM_MESA:-}" ]]; then
		log "Vulkan driver: the system's (LEONUESEN_SYSTEM_MESA)"
	elif [[ -n "${VK_DRIVER_FILES:-}${VK_ICD_FILENAMES:-}" ]]; then
		log "Vulkan driver: as given (VK_DRIVER_FILES=${VK_DRIVER_FILES:-} VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-})"
	elif [[ -f "$icd" ]]; then
		export VK_DRIVER_FILES="$icd"
		log "Vulkan driver: RADV from the AppImage ($(head -n 1 "$HERE/lib/mesa/MESA.info" 2>/dev/null)); LEONUESEN_SYSTEM_MESA=1: the system's"
	else
		log "Vulkan driver: the system's (no RADV in this AppImage)"
	fi
	# The layer compiles a few helper shaders of its own when it starts
	# (indirect-argument clamp, depth planes, ...). Wine's built-in
	# d3dcompiler_47 refuses parts of them, so the AppImage carries
	# Microsoft's (from the Windows SDK's redistributables) and Wine is told
	# to take that one.
	if [[ -f "$HERE/bin/d3dcompiler_47.dll" ]]; then
		export WINEDLLOVERRIDES="d3dcompiler_47=n,b${WINEDLLOVERRIDES:+;$WINEDLLOVERRIDES}"
		log "shader compiler for the layer's own shaders: Microsoft's d3dcompiler_47 from the AppImage"
	else
		log "shader compiler for the layer's own shaders: Wine's built-in one (none in the AppImage)"
	fi
	# The title stops when one of its fixed-size pools is full (about 7-8
	# minutes into the opening scene, VIctory #698); the loader turns those
	# stops into the allocator's own null return. LEONUESEN_POOL_ASSERT=1
	# keeps the title's stop.
	if [[ -z "${LEONUESEN_POOL_ASSERT:-}" ]]; then
		export VICTORY_POOL_NO_ASSERT="${VICTORY_POOL_NO_ASSERT:-1}"
	fi
	log "pool stops: VICTORY_POOL_NO_ASSERT=${VICTORY_POOL_NO_ASSERT:-0} (LEONUESEN_POOL_ASSERT=1 keeps the title's stop)"
	# Every pipeline the title creates is written down (in the cache), so
	# that `victory warm` makes them before the next start and the driver's
	# disk cache has them when a draw asks.
	export VICTORY_PIPELINE_BOOK="${VICTORY_PIPELINE_BOOK:-1}"
	RUN_PROTON="$PROTON"
	view_tree_server
}

# Runs victory.exe with the paths and log level set.
victory() {
	export VICTORY_GAME_DIR VICTORY_CACHE_DIR VICTORY_DATA_DIR VICTORY_LOG
	VICTORY_GAME_DIR="$(winpath "$GAME_DIR")"
	VICTORY_CACHE_DIR="$(winpath "$CACHE")"
	VICTORY_DATA_DIR="$(winpath "$SAVES")"
	if [[ -n "${LEONUESEN_DEBUG:-}" ]]; then VICTORY_LOG="${VICTORY_LOG:-debug}"; else VICTORY_LOG="${VICTORY_LOG:-info}"; fi
	# Through Proton the program's own output reaches no terminal: it writes
	# its log to a file as well, which is streamed into the master log.
	local own="$LOG_DIR/victory-$(date +%Y%m%d-%H%M%S)-$$-$1.log"
	: >"$own"
	# Held open too (descriptor 8): the program writes the file by name.
	exec 8<"$own"
	export VICTORY_LOG_FILE
	VICTORY_LOG_FILE="$(winpath "$own")"
	log "VICTORY_GAME_DIR=$VICTORY_GAME_DIR VICTORY_CACHE_DIR=$VICTORY_CACHE_DIR VICTORY_DATA_DIR=$VICTORY_DATA_DIR VICTORY_LOG=$VICTORY_LOG"
	log "program log: $own (streamed below with 'victory|')"
	[[ -f "$EXE" ]] || die "victory.exe fehlt im AppImage / missing: $EXE"
	tail -n +1 -F "$own" 2>/dev/null > >(while IFS= read -r line; do printf '[%s] victory| %s\n' "$(date +%H:%M:%S)" "$line"; done | tee -a /dev/fd/9 >&2) &
	local streamer=$!
	local rc
	export NO_COLOR=1
	if [[ "$RUN_PROTON" == */proton ]]; then
		SKIP_OWN_LINES=1 logged "$RUN_PROTON" run "$EXE" "$@"
	else
		SKIP_OWN_LINES=1 logged "$RUN_PROTON" "$EXE" "$@"
	fi
	rc=$?
	sleep 1
	kill "$streamer" 2>/dev/null
	wait "$streamer" 2>/dev/null
	sleep 0.2
	if [[ ! -s "$own" && -s /proc/$$/fd/8 ]]; then
		log "the program's log file was deleted or replaced during the run; its lines, from the copy held open:"
		cat /proc/$$/fd/8 >"$own" 2>/dev/null
		while IFS= read -r line; do printf '[%s] victory| %s\n' "$(date +%H:%M:%S)" "$line"; done <"$own" | tee -a /dev/fd/9 >/dev/null
	fi
	[[ -s "$own" ]] || log "the program wrote nothing to its log"
	exec 8<&-
	return "$rc"
}

# ---------------------------------------------------------------------------
# Setup: game folder and executable

setup_game() {
	section "Game files"
	if [[ -z "$GAME_DIR" || ! -d "$GAME_DIR" || "${1:-}" == force ]]; then
		ui_info "Bitte wähle den Spielordner.\n\nChoose the game folder."
		GAME_DIR="$(ui_folder "Spielordner / Game folder")"
		[[ -d "$GAME_DIR" ]] || die "Kein gültiger Ordner gewählt / no folder chosen: '$GAME_DIR'"
		TITLE_EXE=""
	fi
	if [[ -z "$TITLE_EXE" || ! -f "$TITLE_EXE" ]]; then
		local exes
		mapfile -t exes < <(find "$GAME_DIR" -maxdepth 2 -iname '*.exe' -printf '%s\t%p\n' 2>/dev/null | sort -rn | cut -f2)
		log "executables found: ${#exes[@]}"
		for e in "${exes[@]}"; do log "  $e"; done
		if [[ ${#exes[@]} -eq 1 ]]; then
			TITLE_EXE="${exes[0]}"
		else
			ui_info "Bitte wähle die ausführbare Datei des Titels (.exe).\n\nChoose the title's executable (.exe)."
			TITLE_EXE="$(ui_file "Titel-exe / Title executable" "$GAME_DIR")"
		fi
		[[ -f "$TITLE_EXE" ]] || die "Keine exe gewählt / no executable chosen"
	fi
	save_conf
	log "game folder: $GAME_DIR ($(du -sh "$GAME_DIR" 2>/dev/null | cut -f1))"
	log "title executable: $TITLE_EXE ($(stat -c %s "$TITLE_EXE" 2>/dev/null) bytes)"
}

# ---------------------------------------------------------------------------
# Shader cache

# The prebuild: `victory shaders` translates every program of the shader
# pack into the shader cache (after an update or when the game files
# changed); `victory warm` makes the host pipelines earlier runs wrote down
# (every start; a compiler that crashes costs one pipeline, named in
# warm-bad.txt). Both keep what they have.
game_id() { printf '%s %s' "$GAME_DIR" "$(stat -c '%s %Y' "$TITLE_EXE" 2>/dev/null)"; }

shaders_current() {
	[[ -f "$STAMP" ]] && [[ "$(cat "$STAMP")" == "$VERSION $(game_id)" ]]
}

# Before a run: the full prebuild after an update or new game files, else
# only the pipelines written down since.
prepare() {
	if shaders_current; then
		log "shader cache is current for this version"
		prebuild_pipelines || true
	else
		log "new version or new game files: the shader cache first"
		prebuild || true
	fi
}

# Minutes and seconds: 75 -> 1:15.
mmss() { printf '%d:%02d' $(($1 / 60)) $(($1 % 60)); }

# The prebuild's progress reaches no terminal through Proton, so the program
# rewrites VICTORY_PROGRESS_FILE about once a second ("<phase> <done>
# <total> <seconds>"). This draws it: a bar in the terminal (redrawn in
# place), a progress window where zenity or kdialog (with qdbus) is there,
# and a line in the master log at every tenth. When no pipeline finishes
# for a while it says so: one large pipeline can keep the driver busy for
# minutes. Runs in the background until stopped.
progress_watch() {
	local file="$1" label="${2:-Shader-Vorbau / prebuild}" tty="" gui="" ref="" qd="" fifo="" own="" want_own=""
	[[ -t 2 ]] && tty=1
	if launcher_possible; then
		# The start window's look (it reads the file itself), once the step
		# has taken two seconds: the pipelines' step at every start is mostly
		# done sooner.
		want_own=1
	elif have zenity && [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
		fifo="$(mktemp -u "${TMPDIR:-/tmp}/leonuesen-progress.XXXXXX")"
		if mkfifo "$fifo"; then
			exec 7<>"$fifo"
			zenity --progress --title "$APP" --text "$label …" \
				--percentage 0 --no-cancel --width 520 <&7 >/dev/null 2>&1 &
			gui=$!
		fi
	elif have kdialog && [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
		for qd in qdbus6 qdbus-qt6 qdbus; do have "$qd" && break; qd=""; done
		[[ -n "$qd" ]] && ref="$(kdialog --title "$APP" --progressbar "$label …" 100 2>/dev/null)"
	fi
	stop() {
		[[ -n "$tty" ]] && printf '\n' >&2
		[[ -n "$own" ]] && kill "$own" 2>/dev/null
		[[ -n "$gui" ]] && kill "$gui" 2>/dev/null
		[[ -n "$fifo" ]] && { exec 7>&-; rm -f "$fifo"; }
		# shellcheck disable=SC2086
		[[ -n "$ref" ]] && $qd $ref close >/dev/null 2>&1
		exit 0
	}
	trap stop TERM INT
	local spin='|/-\' i=0 phase made total secs pct=0 tenth=0 last_made=-1 since=$SECONDS t0=$SECONDS
	local bar text rate eta width=30 fill
	while :; do
		sleep 1
		if [[ -n "$want_own" && -z "$own" ]] && ((SECONDS - t0 >= 2)); then
			env -u WAYLAND_DISPLAY "$HERE/bin/leonuesen-menu" --progress "$file" --label "${label%% / *}" \
				--note "Das Spiel startet danach von selbst." \
				--version "$APP $(version_label "$VERSION")" >/dev/null 2>>"$LOG_DIR/menu.log" &
			own=$!
		fi
		i=$(((i + 1) % 4))
		phase="" made=0 total=0 secs=0
		[[ -r "$file" ]] && read -r phase made total secs <"$file" 2>/dev/null
		if [[ "$phase" == pipelines || "$phase" == shaders || "$phase" == done ]] && ((total > 0)); then
			((made != last_made)) && { last_made=$made; since=$SECONDS; }
			pct=$((made * 100 / total))
			fill=$((pct * width / 100))
			printf -v bar '%*s' "$fill" ''; bar="${bar// /█}"
			printf -v text '%*s' $((width - fill)) ''; bar="$bar${text// /░}"
			eta=""
			if ((made > 0 && secs > 0 && made < total)); then
				rate=$(((total - made) * secs / made))
				eta=" · noch ~$(mmss "$rate") / ~$(mmss "$rate") left"
			fi
			text="$label [$bar] $pct %  $made/$total  $(mmss "$secs")$eta"
			if ((SECONDS - since >= 90)); then
				text="$text · ein großer Schritt braucht gerade länger ($(mmss $((SECONDS - since)))), bitte nicht abbrechen / one large step is taking longer, please do not stop"
			fi
			if ((pct / 10 > tenth)); then
				tenth=$((pct / 10))
				log "$label: $pct % ($made/$total, $(mmss "$secs"))"
			fi
		else
			pct=0
			text="$label: startet / starting … $(mmss $((SECONDS - t0)))"
		fi
		[[ -n "$tty" ]] && printf '\r\033[K%s %s' "${spin:$i:1}" "$text" >&2
		if [[ -n "$gui" ]]; then
			if kill -0 "$gui" 2>/dev/null; then printf '%s\n# %s\n' "$pct" "$text" >&7; else gui=""; fi
		fi
		# shellcheck disable=SC2086
		[[ -n "$ref" ]] && { $qd $ref Set "" value "$pct" >/dev/null 2>&1; $qd $ref setLabelText "$text" >/dev/null 2>&1; }
	done
}

# One prebuild step with its progress drawn: <phase label> <victory args...>
prebuild_step() {
	local label="$1" watcher rc=0 progress="$CACHE/prebuild-progress.txt"
	shift
	rm -f "$progress"
	export VICTORY_PROGRESS_FILE
	VICTORY_PROGRESS_FILE="$(winpath "$progress")"
	progress_watch "$progress" "$label" &
	watcher=$!
	victory "$@" || rc=$?
	kill -TERM "$watcher" 2>/dev/null
	wait "$watcher" 2>/dev/null
	unset VICTORY_PROGRESS_FILE
	return $rc
}

# Step 1, after an update or when the game files changed: every program of
# the title's shader pack translated into the shader cache (`victory
# shaders`). Step 2, at every start: the host pipelines of every pipeline
# earlier runs wrote down (`victory warm`, each batch in a process of its
# own, so a compiler that crashes costs one pipeline); quick when nothing is
# new.
prebuild() {
	section "Shader and pipeline prebuild"
	log "caches: $CACHE/shaders and $CACHE/pipelines"
	local t0=$SECONDS pack jobs rc=0
	pack="$(find "$GAME_DIR" -maxdepth 2 -iname shaders.rpf 2>/dev/null | head -n 1)"
	if [[ -z "$pack" ]]; then
		log "prebuild: no shaders.rpf in $GAME_DIR; the title translates on first use"
		rc=1
	else
		# Half the threads, at most 8: each worker holds its programs in memory.
		jobs=$(($(nproc) / 2))
		((jobs < 1)) && jobs=1
		((jobs > 8)) && jobs=8
		log "shader pack: $pack ($jobs workers)"
		if prebuild_step "Shader übersetzen / translating shaders" shaders --jobs "$jobs" "$(winpath "$pack")"; then
			echo "$VERSION $(game_id)" >"$STAMP"
			log "shaders translated in $(mmss $((SECONDS - t0))) min"
		else
			rc=1
			log "translating the shaders stopped after $(mmss $((SECONDS - t0))) min; the next start goes on"
		fi
	fi
	prebuild_pipelines || rc=1
	if ((rc == 0)); then
		log ">>> Vorbereitung fertig nach $(mmss $((SECONDS - t0))) min - das Spiel startet jetzt / prebuild done, the title starts now <<<"
	else
		log ">>> Vorbereitung nicht ganz fertig - das Spiel startet trotzdem; beim nächsten Start geht sie weiter / prebuild not complete, the title starts anyway; the next start goes on <<<"
	fi
	return $rc
}

prebuild_pipelines() {
	local t0=$SECONDS procs
	if [[ ! -d "$CACHE/pipelines" ]]; then
		log "pipelines: none written down yet (the first run writes them down while playing; the next start makes them first)"
		return 0
	fi
	# A quarter of the threads, at most 4 processes: each holds a compiler.
	procs=$(($(nproc) / 4))
	((procs < 1)) && procs=1
	((procs > 4)) && procs=4
	# Those the title drew with (early-pipelines.txt) unless
	# LEONUESEN_WARM_ALL=1: the title creates some 80,000 at loading, which
	# take a quarter of an hour and more; the rest are made while playing,
	# and no frame waits for one that takes long.
	local -a which=(--used)
	[[ -n "${LEONUESEN_WARM_ALL:-}" ]] && which=()
	if prebuild_step "Pipelines bauen / building pipelines" warm --jobs "$procs" "${which[@]}"; then
		log "pipelines written down by earlier runs: made in $(mmss $((SECONDS - t0))) min (none on the first start: they are written down while playing)"
	else
		log "making the pipelines stopped after $(mmss $((SECONDS - t0))) min; the next start goes on"
		return 1
	fi
}

# ---------------------------------------------------------------------------
# Updates from the user's own releases

# A newer release with the AppImage and its checksum: UPDATE_TAG, UPDATE_URL
# and UPDATE_SUM set, and true; else false.
UPDATE_TAG="" UPDATE_URL="" UPDATE_SUM=""
find_update() {
	section "Update check"
	UPDATE_TAG="" UPDATE_URL="" UPDATE_SUM=""
	if [[ -n "${LEONUESEN_NO_UPDATE:-}" ]]; then log "off (LEONUESEN_NO_UPDATE)"; return 1; fi
	if [[ -z "${APPIMAGE:-}" ]]; then log "not running as an AppImage; skipped"; return 1; fi
	have curl || { log "curl missing; skipped"; return 1; }
	local json code
	json="$(mktemp)"
	code="$(curl -sS -m 15 -o "$json" -w '%{http_code}' -H 'Accept: application/vnd.github+json' "https://api.github.com/repos/$REPO/releases/latest" 2>&9)"
	if [[ "$code" != 200 ]]; then
		log "no public release reachable (HTTP $code); the repository is probably private right now"
		rm -f "$json"
		return 1
	fi
	local tag url sum
	tag="$(grep -m1 '"tag_name"' "$json" | sed -E 's/.*"tag_name": *"([^"]+)".*/\1/')"
	url="$(grep -o "\"browser_download_url\": *\"[^\"]*/$ASSET\"" "$json" | sed -E 's/.*"(https[^"]+)"/\1/')"
	sum="$(grep -o "\"browser_download_url\": *\"[^\"]*/$ASSET.sha256\"" "$json" | sed -E 's/.*"(https[^"]+)"/\1/')"
	rm -f "$json"
	log "installed: $(version_label "$VERSION"), latest release: $(version_label "$tag")"
	if ! version_newer "$VERSION" "$tag"; then log "up to date"; return 1; fi
	if [[ -z "$url" || -z "$sum" ]]; then log "release $tag has no $ASSET with checksum; skipped"; return 1; fi
	UPDATE_TAG="$tag" UPDATE_URL="$url" UPDATE_SUM="$sum"
	log "update available: $(version_label "$tag")"
}

# The update check with a question (without the start window).
check_update() {
	find_update || return 0
	offer_update
}

offer_update() {
	local tag="$UPDATE_TAG"
	[[ -n "$tag" ]] || return 0
	ui_yesno "Update verfügbar: $(version_label "$tag") (installiert: $(version_label "$VERSION")).\nJetzt aktualisieren? Einstellungen, Spielstände und Logs bleiben erhalten.\n\nUpdate available. Update now?" || return 0
	do_update "$UPDATE_TAG" "$UPDATE_URL" "$UPDATE_SUM"
}

do_update() {
	local tag="$1" url="$2" sum="$3" dest="${APPIMAGE}"
	section "Update to $tag"
	local tmp="$dest.download" progress="$CACHE/update-progress.txt" total=0 window="" pid rc=0 t0=$SECONDS
	if launcher_possible; then
		# The download's progress in a window: the bytes there of the size the
		# server gives.
		mkdir -p "$CACHE"
		total="$(curl -sIL -m 20 "$url" 2>/dev/null | tr -d '\r' | awk 'tolower($1) == "content-length:" { n = $2 } END { print n + 0 }')"
		echo "download 0 ${total:-0} 0" >"$progress"
		env -u WAYLAND_DISPLAY "$HERE/bin/leonuesen-menu" --progress "$progress" --bytes --label "Update auf $(version_label "$tag")" \
			--note "Einstellungen, Spielstände und Logs bleiben erhalten. Danach startet Leonuesen neu." \
			--version "$APP $(version_label "$VERSION")" >/dev/null 2>>"$LOG_DIR/menu.log" &
		window=$!
	fi
	log "\$ curl -fL --retry 3 -o $tmp $url"
	curl -fsSL --retry 3 -o "$tmp" "$url" 2>&9 &
	pid=$!
	while kill -0 "$pid" 2>/dev/null; do
		sleep 1
		[[ -n "$window" ]] && echo "download $(stat -c %s "$tmp" 2>/dev/null || echo 0) ${total:-0} $((SECONDS - t0))" >"$progress.part" && mv -f "$progress.part" "$progress"
	done
	wait "$pid" || rc=$?
	[[ -n "$window" ]] && kill "$window" 2>/dev/null
	log "download: exit code $rc, $(stat -c %s "$tmp" 2>/dev/null || echo 0) bytes in $(mmss $((SECONDS - t0))) min"
	((rc == 0)) || { rm -f "$tmp"; die "Download fehlgeschlagen / download failed"; }
	local want got
	want="$(curl -fsSL "$sum" | awk '{print $1}')"
	got="$(sha256sum "$tmp" | awk '{print $1}')"
	log "sha256 expected $want, got $got"
	if [[ -z "$want" || "$want" != "$got" ]]; then rm -f "$tmp"; die "Prüfsumme stimmt nicht, Update verworfen / checksum mismatch, update discarded"; fi
	chmod +x "$tmp"
	mv -f "$tmp" "$dest" || die "Konnte $dest nicht ersetzen / could not replace $dest"
	# Started again as the user started it: up to test.15 the new AppImage
	# was given this function's arguments (the tag, the download's and the
	# checksum's addresses) and ended with "unknown option".
	log "updated; restarting as started: $dest ${MAIN_ARGS[*]:-(the start window)}"
	publish_log
	exec "$dest" "${MAIN_ARGS[@]}"
}

# ---------------------------------------------------------------------------
# Report for debugging: master log, crash log and settings in one archive.

report() {
	local out="$HOME/leonuesen-report-$(date +%Y%m%d-%H%M%S).tar.gz"
	local files=("$LOG_DIR"/master-*.log "$LOG_DIR"/victory-*.log "$CONF")
	local frames
	frames="$(ls -1dt "$LOG_DIR"/frames-* 2>/dev/null | head -1)"
	[[ -n "$frames" ]] && files+=("$frames")
	while IFS= read -r f; do files+=("$f"); done < <(find "$SAVES" -name crashes.log 2>/dev/null)
	tar -czf "$out" --ignore-failed-read "${files[@]}" 2>/dev/null
	log "report written: $out"
	ui_info "Bericht gespeichert / report saved:\n$out"
}

# ---------------------------------------------------------------------------
# Console profile

# The title sizes its memory, resolution and assets by the console it sees.
# Series S is the default: this base runs it with its interface plane (menus
# and HUD), and with the PC FidelityFX upscaler it is its recommended mode
# (720p upscaled): less memory and less work for the card.
# LEONUESEN_CONSOLE=series-x asks for Series X.
console_choice() {
	case "${LEONUESEN_CONSOLE:-}" in
	series-x | series-s) echo "$LEONUESEN_CONSOLE"; return ;;
	"") ;;
	*) log "LEONUESEN_CONSOLE=$LEONUESEN_CONSOLE is neither series-x nor series-s; ignored" ;;
	esac
	# Series S: the profile this fork validated on an RX 6600 (8 GB), with
	# FidelityFX; LEONUESEN_CONSOLE=series-x asks for Series X.
	echo series-s
}

# The title upscales with AMD FidelityFX. AMD's PC FidelityFX loader for
# D3D12 (amd_fidelityfx_loader_dx12.dll, from the FidelityFX SDK's signedbin
# folder, MIT) can answer its calls on the host GPU (VICTORY_FFX_DIR);
# without it the title's own console upscaler runs. The user's copy is looked
# for in LEONUESEN_FIDELITYFX=<folder>, else in the data folder's fidelityfx/
# (subfolders too).
fidelityfx() {
	[[ -n "${VICTORY_FFX_DIR:-}" ]] && { log "FidelityFX: VICTORY_FFX_DIR=$VICTORY_FFX_DIR (set by hand)"; return; }
	local root="${LEONUESEN_FIDELITYFX:-$DATA_ROOT/fidelityfx}" dll
	dll="$(find "$root" -maxdepth 5 -iname amd_fidelityfx_loader_dx12.dll 2>/dev/null | head -n 1)"
	if [[ -n "$dll" ]]; then
		export VICTORY_FFX_DIR
		VICTORY_FFX_DIR="$(winpath "$(dirname "$dll")")"
		log "FidelityFX: the PC loader in $(dirname "$dll") serves the title's upscaler (VICTORY_FFX_DIR)"
	else
		log "FidelityFX: none in $root; the title's own console upscaler runs (put the FidelityFX SDK's signedbin folder, with amd_fidelityfx_loader_dx12.dll, into $DATA_ROOT/fidelityfx to let the PC's serve it)"
	fi
}

# The fork's validated settings (scripts/play.ps1, measured on Windows with
# an RX 6600 8 GB, an i7-14700KF and 24 GB: about 10 fps in the map on Series
# S), each only if not set: the common ones, the non-safe ones, and for
# Series S the performance profile with FidelityFX. Under Proton, from
# cool_fox's measurements there: VICTORY_COMMITTED_QUERY=1 (not
# QueryWorkingSetEx, which holds Wine's memory lock for seconds) and
# VICTORY_GUARD_REST=50000 (fewer protection changes, dear under Wine).
# FidelityFX picks its upscaler (auto; play.ps1 asks for FSR 4 on Windows);
# frame generation, which replaces the swap chain, only with
# LEONUESEN_FRAMEGEN=1 (not tried under Proton).
# MangoHud's overlay (frame rate, frame time, the card's load and memory)
# with LEONUESEN_HUD=1, if its Vulkan layer is installed; SteamOS brings one
# for its own overlay.
hud() {
	local limit="${LEONUESEN_FPS_LIMIT:-0}"
	[[ "$limit" =~ ^[0-9]+$ ]] || limit=0
	if [[ "${LEONUESEN_HUD:-1}" == 0 && "$limit" == 0 ]]; then
		log "overlay: MangoHud off (LEONUESEN_HUD=0)"
		return 0
	fi
	local layer=""
	for layer in /usr/share/vulkan/implicit_layer.d/*[Mm]ango[Hh]ud*.json \
		/etc/vulkan/implicit_layer.d/*[Mm]ango[Hh]ud*.json \
		"$HOME"/.local/share/vulkan/implicit_layer.d/*[Mm]ango[Hh]ud*.json; do
		[[ -f "$layer" ]] && break
		layer=""
	done
	if [[ -n "$layer" ]]; then
		export MANGOHUD=1
		# Laid out as Steam's performance overlay: frame rate and frame
		# time with its graph, the card's load, clock, temperature and
		# power, its memory, the processor's load and temperature, memory.
		if [[ "${LEONUESEN_HUD:-1}" == 0 ]]; then
			# Only the frame limit: the overlay itself hidden.
			export MANGOHUD_CONFIG="no_display"
		else
			export MANGOHUD_CONFIG="${MANGOHUD_CONFIG:-fps,frametime,frame_timing=1,gpu_stats,gpu_core_clock,gpu_temp,gpu_power,vram,cpu_stats,cpu_temp,ram,position=top-left,background_alpha=0.45,round_corners=8,font_size=22}"
		fi
		# The frame limit (LEONUESEN_FPS_LIMIT, F1: Bildratenbegrenzung):
		# MangoHud holds the pictures shown (frame generation's counted) to
		# even intervals; it adds no frames and cannot make the game's own
		# time run faster.
		if [[ "$limit" != 0 ]]; then
			MANGOHUD_CONFIG+=",fps_limit=$limit,fps_limit_method=late"
			log "frame limit: $limit pictures a second, evenly spaced (MangoHud fps_limit; LEONUESEN_FPS_LIMIT=0: none)"
		fi
		# The layer's own figures sit in the same corner (with our own
		# frames in between they showed over MangoHud's, test.26): off
		# beside it.
		if [[ "${VICTORY_FPS:-0}" != 0 && "${LEONUESEN_HUD:-1}" != 0 ]]; then
			export VICTORY_FPS=0
			log "overlay: the layer's own figures off beside MangoHud (LEONUESEN_HUD=0 shows them alone)"
		fi
		if [[ "${LEONUESEN_HUD:-1}" == 0 ]]; then
			log "overlay: MangoHud hidden, for the frame limit only ($layer)"
		else
			log "overlay: MangoHud ($layer)"
		fi
	else
		log "overlay: no MangoHud layer is installed (the frame rate is in this log once a second; F1: Layer-Details shows the layer's own)"
		[[ "$limit" != 0 ]] && log "frame limit: $limit asked for, but it needs MangoHud's layer; none"
	fi
}

dark_profile() {
	local console="$1" kv set=()
	# The threads that refresh the copies, merge what comes back and scan
	# for writes beside the submitting thread: the layer keeps a quarter of
	# the processor's threads (4 of 16), and with 160 to 260 MB of copies a
	# frame their refreshes took 22 to 66 ms of it while the processor as a
	# whole was 60 % busy (test.8). Half less two (6 of 16, 4 to 8).
	local wide
	# test.23: half (8 of 16). In normal play the seconds under 10 frames
	# were those of scene cuts, with copies of 46 ms a frame (120 to 135 MB)
	# against 22 ms (80 MB) in the fast ones, while the processor as a whole
	# was 61 to 68 % busy (MangoHud, test.21 and test.22).
	wide=$(($(nproc 2>/dev/null || echo 8) / 2))
	((wide < 4)) && wide=4
	((wide > 8)) && wide=8
	local -a common=(VICTORY_WIDE_THREADS="$wide" VICTORY_DISPLAY_MODE=1920x1080 VICTORY_AMBIENT_HISTORY_LIMIT=0 VICTORY_TEXTURE_NO_WAIT=1
		VICTORY_RELAY=2 VICTORY_WIDE_BACK=1 VICTORY_CARD_REHASH_RUNS=1 VICTORY_JOIN_COPIES=1 VICTORY_INDIRECT_WINDOW=1
		VICTORY_RELAY_COPY=1 VICTORY_CARD_STEPS=2 VICTORY_INDIRECT_BATCH=2 VICTORY_MAP_THREADS=1
		VICTORY_TITLE_PRIORITIES=0 VICTORY_CARD_AWAKE=1 VICTORY_SHOW_AFTER=1 VICTORY_AMBIENT=0.8
		VICTORY_D3D12_DRED=light VICTORY_SKIP_PIPELINES=none VICTORY_JOIN_PARTS=4 VICTORY_TEXTURE_STAGE_MS=16
		VICTORY_COMMITTED_QUERY=1 VICTORY_GUARD_REST=50000)
	local -a series_s=(VICTORY_PORT_DESCRIPTORS=1 VICTORY_PORT_GUARD=1 VICTORY_PORT_JOURNAL=1
		VICTORY_PORT_CONSTANTS=1 VICTORY_LATE_WAIT=3 VICTORY_ASYNC_PRESENT_COPY=1 VICTORY_INPLACE=2
		VICTORY_RECORDED_BUFFERS=1 VICTORY_UAV_WRITE_PROOF=1 VICTORY_CARD_BUFFERS_MB=768
		VICTORY_CARD_BUFFERS_MIN_KB=4096 VICTORY_CARD_SMALL_MB=256 VICTORY_UNDER_WIDE=0 VICTORY_LAND_ECHO=0
		VICTORY_LAND_THREADS=8)
	# Room the texture queue keeps for the render targets a world makes in
	# its first frames: the layer's 3,072 MB were measured on a larger card
	# with the Series X profile. With Series S at 1920x1080 on an RX 6600 XT
	# the targets came to 1,170 to 1,430 MB (test.13 to test.15), and the
	# rest of that room stood empty while textures waited in the first
	# world's first 40 seconds (the cutscene before the boat mission:
	# untextured, flat people where the scenes cut).
	series_s+=(VICTORY_CARD_ROOM_FOR_TARGETS_MB=1792)
	# test.38, from darksidexc (79defa6, A/B in the run on an RX 6600): a
	# write fault's store is done beside the guard instead of opening the
	# block (VICTORY_STORE_BESIDE=1: some 72 % fewer pages written, median
	# frame about 3 % better, a smoother tail), and a write opens every view
	# of its page, not one (VICTORY_OPEN_ONE_VIEW=0: the one-view way cost
	# 19 to 22 % more per draw from faults again). Either =0/=1 as before.
	series_s+=(VICTORY_STORE_BESIDE=1 VICTORY_OPEN_ONE_VIEW=0)
	local -a series_x=(VICTORY_WINDOW_MAX=1600x900)
	# A window by default (screenshots, other programs beside it); the
	# picture stays 1920x1080 and is scaled into it. play.ps1's borderless
	# fullscreen with LEONUESEN_FULLSCREEN=1.
	local -a display=(VICTORY_BORDERLESS=0 VICTORY_WINDOW_MAX=1600x900)
	if [[ -n "${LEONUESEN_FULLSCREEN:-}" ]]; then display=(VICTORY_BORDERLESS=1); fi
	# Where the card reads the title's memory from. play.ps1 (Windows, an
	# 8 GB card with 200 MB to spare) reads windows of it and buffers under
	# 4 MiB in place (VICTORY_INPLACE=2), in the PC's memory, together with
	# late submissions: what a submission run later reads there may already
	# be the next frame's (inplace.rs: "do not combine 2 with late wait"),
	# as the intro video showed, a step forward and back again. And every
	# load of a shader there crosses the bus: under Proton the card stood at
	# 20 W and low clocks while the frame waited 950 ms for it.
	#   copies:           copies made when a submission is made, no memory
	#                     in place; play.ps1's card limits otherwise. Reached
	#                     8 to 12 fps in the prison (test.7), the card idle a
	#                     third of the time, while the CPU snapshotted 77 MB a
	#                     frame of copies the card could look through itself
	#                     (the layer's own hint: VICTORY_CARD_BUFFERS_MIN_MB=1).
	#   card (default):   the same, and copies from 64 KiB on the card, up to
	#                     1.25 GB (640 MB of them under 16 MiB). Up to test.14
	#                     1 GB and 512 MB: the copies stood at 957 MB of it
	#                     with 1.3 GB of the card's budget unused, and 11 MB a
	#                     frame of copies in the PC's memory that shaders
	#                     write were snapshotted by the CPU.
	#   ps1 (or pc):      play.ps1's, as the first builds that reached the game.
	local -a buffers=(VICTORY_INPLACE=0 VICTORY_CARD_BUFFERS_MIN_KB=64 VICTORY_CARD_BUFFERS_MB=1280 VICTORY_CARD_SMALL_MB=640)
	case "${LEONUESEN_BUFFERS:-card}" in
	copies) buffers=(VICTORY_INPLACE=0) ;;
	ps1 | pc) buffers=() ;;
	esac
	# play.ps1 sends the copy to the back buffer as a flight of its own
	# (VICTORY_ASYNC_PRESENT_COPY=1). Under Proton the intro video, the one
	# picture at 30 fps, stepped forward and back again in every build of
	# this line: a present that overtakes its copy shows the back buffer's
	# older frame. LEONUESEN_ASYNC_PRESENT=1: play.ps1's.
	[[ "${LEONUESEN_ASYNC_PRESENT:-0}" == 1 ]] || buffers+=(VICTORY_ASYNC_PRESENT_COPY=0)
	local -a all=("${common[@]}" "${display[@]}" "${buffers[@]}")
	if [[ "$console" == series-s ]]; then all+=("${series_s[@]}"); else all+=("${series_x[@]}"); fi
	for kv in "${all[@]}"; do
		if [[ -z "$(printenv "${kv%%=*}")" ]]; then
			export "${kv?}"
			set+=("$kv")
		fi
	done
	log "settings of this fork ($console, scripts/play.ps1; Proton: from cool_fox): ${set[*]}"
	if [[ "${VICTORY_BORDERLESS:-0}" == 1 ]]; then
		log "display: borderless fullscreen (LEONUESEN_FULLSCREEN=1)"
	else
		log "display: a window of at most ${VICTORY_WINDOW_MAX:-the screen}, the picture ${VICTORY_DISPLAY_MODE:-1920x1080} (LEONUESEN_FULLSCREEN=1: borderless fullscreen)"
	fi
	log "ray tracing: off (VICTORY_BVH_BUILDER=${VICTORY_BVH_BUILDER:-0}; the title's own estimate lights the rooms)"
	log "title memory: ${LEONUESEN_BUFFERS:-card} (in place: VICTORY_INPLACE=${VICTORY_INPLACE:-0}; copies on the card from ${VICTORY_CARD_BUFFERS_MIN_KB:-?} KiB, up to ${VICTORY_CARD_BUFFERS_MB:-?} MB; LEONUESEN_BUFFERS=copies|card|ps1); present copy as a flight: ${VICTORY_ASYNC_PRESENT_COPY:-?} (LEONUESEN_ASYNC_PRESENT=1: play.ps1's)"
	hud
	# Blocks the title wrote that rest open after their write fault
	# (VICTORY_GUARD_REST above) go up by what differs once a copy took them
	# since the fault (VICTORY_REST_DIFF, test.13: in test.12 they went up
	# whole at every refresh, 152 MB a frame of the 174 MB heap);
	# LEONUESEN_UPLOAD=whole: whole, as before.
	if [[ "${LEONUESEN_UPLOAD:-diff}" == whole ]]; then
		export VICTORY_REST_DIFF="${VICTORY_REST_DIFF:-0}"
	fi
	log "uploads to the card: ${LEONUESEN_UPLOAD:-diff} (diff: resting blocks by what differs; LEONUESEN_UPLOAD=whole: whole, as up to test.12)"
	# The scene sharpened on the way to the screen (compose.rs, after AMD
	# FidelityFX CAS): the Series S picture is upscaled by the title and soft.
	export VICTORY_SHARPEN="${VICTORY_SHARPEN:-0.5}"
	log "sharpening: $VICTORY_SHARPEN (VICTORY_SHARPEN=0..1, F1: Schärfe; 0: off)"
	if [[ "$console" == series-s ]]; then
		fidelityfx
		if [[ -n "${VICTORY_FFX_DIR:-}" ]]; then
			export VICTORY_FFX_UPSCALER="${VICTORY_FFX_UPSCALER:-auto}"
			# Frame generation on by default (test.20): it ran under Proton since
			# test.11 (11 frames rendered and 11 generated a second in the
			# measuring runs of test.11 and test.19); LEONUESEN_FRAMEGEN=0: off.
			# LEONUESEN_FRAMEGEN=3 or 4 (test.26): the layer's own frames in
			# between instead (interp.rs, after LakuenRecomp's): 3 or 4 frames
			# shown for each the title makes, evenly, about one frame behind.
			# From test.27 FidelityFX's frame generation is set up for 1 to
			# 4 alike, so that the F1 menu can switch between it and ours
			# while the game runs (ours switches it off while it runs).
			# From test.34 our own frames start without FidelityFX's swap chain
			# (they draw the overlay plane themselves), so that the title keeps
			# its own upscaler with Hochskalierung Spiel: 38 MB a frame copied
			# for the card instead of 88, 0.8 MB copied back instead of 21.6
			# (VIctory-NVIDIA ba360f5f2). Switching between FSR and ours then
			# takes a restart; LEONUESEN_OWN_WITH_FSR=1 sets FidelityFX up as
			# from test.27 to test.33.
			case "${LEONUESEN_FRAMEGEN:-1}" in
			0) export VICTORY_FRAMEGEN="${VICTORY_FRAMEGEN:-0}" VICTORY_INTERP="${VICTORY_INTERP:-0}" ;;
			2 | 3 | 4)
				if [[ "${LEONUESEN_OWN_WITH_FSR:-0}" == 1 ]]; then
					export VICTORY_FRAMEGEN="${VICTORY_FRAMEGEN:-1}"
				else
					export VICTORY_FRAMEGEN="${VICTORY_FRAMEGEN:-0}"
				fi
				export VICTORY_INTERP="${VICTORY_INTERP:-$LEONUESEN_FRAMEGEN}"
				;;
			*) export VICTORY_FRAMEGEN="${VICTORY_FRAMEGEN:-1}" VICTORY_INTERP="${VICTORY_INTERP:-0}" ;;
			esac
			log "FidelityFX: upscaler $VICTORY_FFX_UPSCALER, frame generation $VICTORY_FRAMEGEN (LEONUESEN_FRAMEGEN=0: off); own frames in between: ${VICTORY_INTERP:-0}x (LEONUESEN_FRAMEGEN=2|3|4; the F1 menu switches while the game runs)"
		fi
		# The title's own upscaler on a Series S (VIctory-NVIDIA ba360f5f2:
		# 88 against 38 MB a frame copied for the card, 21.6 against 0.8 MB
		# copied back); FidelityFX with LEONUESEN_UPSCALER=fsr, and always
		# with frame generation, which takes its path.
		if [[ "${LEONUESEN_UPSCALER:-game}" == fsr ]]; then
			export VICTORY_OWN_UPSCALER="${VICTORY_OWN_UPSCALER:-0}"
		fi
		log "upscaler: ${LEONUESEN_UPSCALER:-game} (game: the title's own, FidelityFX only with frame generation; LEONUESEN_UPSCALER=fsr: FidelityFX)"
	fi
}

run_title() {
	section "Start"
	if [[ "${1:-}" == diag ]]; then
		[[ -f "$DIAG_EXE" ]] || die "Diese Version enthält keinen Diagnose-Build / no diagnostics build in this AppImage"
		EXE="$DIAG_EXE"
		# Without the card's timestamps between passes from test.23: with them
		# the measuring run drew the boat whole that normal play drew half
		# black and without its floor (test.22); the run is to see what the
		# release build does. VICTORY_PASS_TIMING=1: the card's time per pass.
		export VICTORY_PASS_TIMING="${VICTORY_PASS_TIMING:-0}"
		log "diagnostics build (VICTORY_PASS_TIMING=$VICTORY_PASS_TIMING: 1 times the card's passes); slower than the release build"
		# This build's open questions, measured in the same run: every 30 s the
		# next combination of the switches named, each phase's frame times in
		# the log ("A/B phase"); VICTORY_AB=0 measures without.
		# (test.14 and test.15 measured VICTORY_REST_CALM and VICTORY_REST_HOT:
		# both stay on; from test.19 the run measures steady by default.)
		# test.35: a submission's guards in one go (VICTORY_GUARD_BATCH), on
		# and off every 30 s. test.36: off by default after a hang, switched
		# here with the asking begun beside the first steps (VICTORY_ASK_FIRST).
		# test.37: protections changed with the guards' lock let go
		# (VICTORY_GUARD_OUTSIDE, on by default) against under it, with
		# VICTORY_ASK_FIRST. VICTORY_GUARD_BATCH stays off.
		# test.38: that with darksidexc's stores beside the guard
		# (VICTORY_STORE_BESIDE) and capped ahead askings (VICTORY_AHEAD_SMALL):
		# eight phases of 30 s, four minutes.
		local ab="${VICTORY_AB:-30,VICTORY_GUARD_OUTSIDE,VICTORY_STORE_BESIDE,VICTORY_AHEAD_SMALL}"
		if [[ "$ab" != 0 ]]; then
			export VICTORY_AB="$ab"
			log "measuring run with A/B phases: VICTORY_AB=$VICTORY_AB"
		else
			unset VICTORY_AB
		fi
	fi
	if [[ "${1:-}" == capture ]]; then
		[[ -f "$DIAG_EXE" ]] || die "Diese Version enthält keinen Diagnose-Build / no diagnostics build in this AppImage"
		EXE="$DIAG_EXE"
		export VICTORY_CAPTURE
		local frames="$LOG_DIR/frames-$(date +%Y%m%d-%H%M%S)"
		mkdir -p "$frames"
		VICTORY_CAPTURE="$(winpath "$frames")"
		log "diagnostics build with frame capture: frames 1, 2, 4, 8 ... go to $frames"
	fi
	# crashes.log lives in the title's folder of the data folder.
	declare -A before=()
	local f
	while IFS= read -r f; do before["$f"]=$(wc -l <"$f"); done < <(find "$SAVES" -name crashes.log 2>/dev/null)
	local console
	console="$(console_choice)"
	log "console profile: $console (RAM $(awk '/MemTotal/{printf "%.1f GiB", $2/1048576}' /proc/meminfo); LEONUESEN_CONSOLE=series-x|series-s decides)"
	# A world run commits about 35 GB (Crimson's figure on Windows with an
	# 8 GB card). Under Linux untouched memory costs nothing, but what the
	# title and the card's overflow do touch must fit into RAM and swap, or
	# the kernel ends the run. Said once per start, with the way out.
	local mem swap
	mem=$(awk '/MemTotal/{print int($2 / 1048576 + 0.5)}' /proc/meminfo)
	swap=$(awk '/SwapTotal/{print int($2 / 1048576 + 0.5)}' /proc/meminfo)
	if ((mem + swap < 40)); then
		log "memory: ${mem} GiB RAM + ${swap} GiB swap; a world run can touch more than that. More swap helps until more RAM is in, e.g. on SteamOS (swap file /home/swapfile, see: swapon --show):"
		log "  sudo swapoff /home/swapfile && sudo fallocate -l 32G /home/swapfile && sudo chmod 600 /home/swapfile && sudo mkswap /home/swapfile && sudo swapon /home/swapfile"
	else
		log "memory: ${mem} GiB RAM + ${swap} GiB swap"
	fi
	dark_profile "$console"
	live_write
	menu_watch_start
	gpu_monitor_start
	victory run "$(winpath "$TITLE_EXE")" --execute --console "$console"
	local rc=$?
	gpu_monitor_stop
	menu_watch_stop
	while IFS= read -r f; do
		local was=${before["$f"]:-0} now
		now=$(wc -l <"$f")
		if ((now > was)); then
			section "New entries in $f"
			tail -n +"$((was + 1))" "$f" | while IFS= read -r l; do log "  $l"; done
		fi
	done < <(find "$SAVES" -name crashes.log 2>/dev/null)
	section "Ended with exit code $rc"
	return "$rc"
}


# ---------------------------------------------------------------------------
# The settings menu while playing: F1 in the game's window (the layer adds a
# line to the keys file, VICTORY_LAUNCHER_KEYS) opens it, over the game,
# which goes on running. Each setting says when it takes effect; "restart"
# ends the game and starts it again with them.

# The menu's value of $1: menu.conf's, else the current one.
menu_value() {
	local key="$1" line value="${!1:-}"
	if [[ -f "$MENU_CONF" ]]; then
		line="$(grep -E "^$key=" "$MENU_CONF" 2>/dev/null | tail -n 1)"
		[[ -n "$line" ]] && value="${line#*=}"
	fi
	printf '%s' "$value"
}

menu_set() { # key value
	local key="$1" value="$2" k
	[[ "$value" =~ ^[A-Za-z0-9._-]*$ ]] || return 1
	mkdir -p "$CONFIG_DIR"
	{
		echo "# Leonuesen: settings of the F1 menu"
		for k in "${MENU_KEYS[@]}"; do
			if [[ "$k" == "$key" ]]; then echo "$k=$value"; else echo "$k=$(menu_value "$k")"; fi
		done
	} >"$MENU_CONF.part" && mv "$MENU_CONF.part" "$MENU_CONF"
	log "menu: $key=${value:-(default)}"
	live_set "$key" "$value"
	# Frame generation while the game runs (test.27): our own 2x, 3x or 4x
	# at once, FidelityFX's when 1 (it is switched off while ours runs).
	if [[ "$key" == LEONUESEN_FRAMEGEN ]]; then
		case "$value" in 2 | 3 | 4) live_set VICTORY_INTERP "$value" ;; *) live_set VICTORY_INTERP 0 ;; esac
	fi
}

# live.conf as this start has the live keys (the menus change them while
# the game runs, menu_set): the layer reads it through VICTORY_LIVE_FILE.
live_write() {
	local k
	mkdir -p "$CONFIG_DIR"
	{
		echo "# Leonuesen: settings the running game takes at once"
		for k in "${LIVE_KEYS[@]}"; do
			[[ -n "${!k:-}" ]] && echo "$k=${!k}"
		done
	} >"$LIVE_CONF.part" && mv -f "$LIVE_CONF.part" "$LIVE_CONF"
	export VICTORY_LIVE_FILE
	VICTORY_LIVE_FILE="$(winpath "$LIVE_CONF")"
	log "live settings for the running game: $(grep -v '^#' "$LIVE_CONF" | tr '\n' ' ')(VICTORY_LIVE_FILE)"
}

# A live key changed in a menu: into live.conf at once.
live_set() { # key value
	local key="$1" value="$2" k line
	[[ " ${LIVE_KEYS[*]} " == *" $key "* && -f "$LIVE_CONF" ]] || return 0
	{
		echo "# Leonuesen: settings the running game takes at once"
		for k in "${LIVE_KEYS[@]}"; do
			if [[ "$k" == "$key" ]]; then
				[[ -n "$value" ]] && echo "$k=$value"
			else
				line="$(grep -E "^$k=" "$LIVE_CONF" 2>/dev/null | tail -n 1)"
				[[ -n "$line" ]] && echo "$line"
			fi
		done
	} >"$LIVE_CONF.part" && mv -f "$LIVE_CONF.part" "$LIVE_CONF"
	log "live: $key=${value:-(default)} for the running game"
}

# menu.conf into the environment (before a start); a value of 0 or nothing
# leaves the switch off, except the ambient level, where 0 is a level.
menu_apply() {
	[[ -f "$MENU_CONF" ]] || return 0
	local k v
	for k in "${MENU_KEYS[@]}"; do
		v="$(menu_value "$k")"
		if [[ "$MENU_FROM_ENV" == *" $k "* && -z "${LEONUESEN_RESTARTED:-}" ]]; then continue; fi
		[[ "$v" =~ ^[A-Za-z0-9._-]*$ ]] || continue
		# 0 is a level for the ambient light, and an "off" that must outlast
		# the defaults of frame generation and the overlay (both on).
		if [[ -z "$v" || ( "$v" == 0 && "$k" != VICTORY_AMBIENT && "$k" != LEONUESEN_FRAMEGEN && "$k" != LEONUESEN_HUD ) ]]; then
			unset "$k"
		else
			export "$k=$v"
		fi
	done
	local shown=""
	for k in "${MENU_KEYS[@]}"; do shown+=" $k=${!k:-}"; done
	log "settings of the F1 menu ($MENU_CONF) applied:$shown"
}

# Ends the game (the menu's restart and quit): every process of the prefix.
menu_stop_game() {
	local dir server
	dir="$(dirname "${RUN_PROTON:-$PROTON}")"
	for server in "$dir/files/bin/wineserver" "$dir/dist/bin/wineserver"; do
		if [[ -x "$server" ]]; then
			WINEPREFIX="$PREFIX/pfx" "$server" -k 2>/dev/null
			return 0
		fi
	done
	log "menu: no wineserver found to end the game"
}

# The menu's own window (bin/leonuesen-menu, LaküenRecomp's look): it is
# given the menu's values and prints "set KEY=VALUE" for each change and
# "action back|restart|measure|quit". False if it is not there or did not start.
menu_window() {
	local bin="$HERE/bin/leonuesen-menu" k out line kv choice=""
	[[ -x "$bin" && -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]] || return 1
	local -a args=(--version "$APP $(version_label "$VERSION")")
	for k in "${MENU_KEYS[@]}"; do args+=("$k=$(menu_value "$k")"); done
	# Through X like the game (under XWayland): there it is placed in the
	# middle of the screen, which Wayland leaves to the desktop.
	out="$(env -u WAYLAND_DISPLAY "$bin" "${args[@]}" 2>>"$LOG_DIR/menu.log")" || { log "menu: its window did not start (see $LOG_DIR/menu.log); the simple menu instead"; return 1; }
	while IFS= read -r line; do
		case "$line" in
		"set "*=*) kv="${line#set }"; menu_set "${kv%%=*}" "${kv#*=}" ;;
		"action "*) choice="${line#action }" ;;
		esac
	done <<<"$out"
	[[ -n "$choice" ]] || return 1
	case "$choice" in
	restart)
		log "menu: restart"
		: >"$MENU_RESTART"
		menu_stop_game ;;
	measure)
		# Once, with the diagnostics build and the card's time per kind of
		# pass (as --diag): the next normal restart is the release build.
		log "menu: restart as a measuring run (diagnostics build, the card's time per kind of pass)"
		echo diag >"$MENU_RESTART"
		menu_stop_game ;;
	quit)
		log "menu: quit"
		menu_stop_game ;;
	*) log "menu: back to the game" ;;
	esac
	return 0
}

menu_show() {
	menu_window && return 0
	local title="$APP - Einstellungen / settings (F1)" choice
	local note="Das Spiel läuft weiter. Änderungen wirken nach „Spiel neu starten“. / The game goes on running; changes take effect after a restart."
	while :; do
		local fs hud con fg amb buf
		buf="$(menu_value LEONUESEN_BUFFERS)"
		fs="$(menu_value LEONUESEN_FULLSCREEN)"; hud="$(menu_value LEONUESEN_HUD)"
		con="$(menu_value LEONUESEN_CONSOLE)"; fg="$(menu_value LEONUESEN_FRAMEGEN)"
		amb="$(menu_value VICTORY_AMBIENT)"
		on() { [[ -n "$1" && "$1" != 0 ]]; }
		local -a items=(
			display "Anzeige / display: $(on "$fs" && echo "Vollbild / fullscreen" || echo "Fenster / window")  [nach Neustart]"
			hud "FPS-Anzeige (Steam-Overlay) / frame rate: $([[ "${hud:-1}" != 0 ]] && echo an || echo aus)  [nach Neustart]"
			ambient "Dunkle Bereiche / dark areas (Lichtschätzung): ${amb:-0.8}  [nach Neustart]"
			console "Konsolenprofil / console: ${con:-series-s}  [nach Neustart]"
			buffers "Speicher des Spiels / title memory: $(case "${buf:-card}" in copies) echo "Kopien" ;; ps1 | pc) echo "direkt (play.ps1)" ;; *) echo "Kopien auf der Grafikkarte (Standard)" ;; esac)  [nach Neustart]"
			framegen "Frame-Generierung / frame generation: $(case "${fg:-1}" in 0) echo aus ;; 2) echo "eigene 2x" ;; 3) echo "eigene 3x" ;; 4) echo "eigene 4x" ;; *) echo "FSR 2x" ;; esac)  [sofort]"
			restart "Spiel neu starten (übernimmt die Änderungen) / restart the game"
			quit "Spiel beenden / quit the game"
			back "Zurück zum Spiel / back to the game"
		)
		if have kdialog; then
			choice="$(kdialog --title "$title" --menu "$note" "${items[@]}" 2>/dev/null)" || choice=back
		elif have zenity; then
			choice="$(zenity --list --title "$title" --text "$note" --width 640 --height 420 \
				--column id --column Einstellung --hide-column 1 --print-column 1 "${items[@]}" 2>/dev/null)" || choice=back
		else
			log "menu: neither kdialog nor zenity is installed"
			return 0
		fi
		case "${choice:-back}" in
		display) if on "$fs"; then menu_set LEONUESEN_FULLSCREEN 0; else menu_set LEONUESEN_FULLSCREEN 1; fi ;;
		hud) if [[ "${hud:-1}" != 0 ]]; then menu_set LEONUESEN_HUD 0; else menu_set LEONUESEN_HUD 1; fi ;;
		framegen) case "${fg:-1}" in 0) menu_set LEONUESEN_FRAMEGEN 1 ;; 2) menu_set LEONUESEN_FRAMEGEN 3 ;; 3) menu_set LEONUESEN_FRAMEGEN 4 ;; 4) menu_set LEONUESEN_FRAMEGEN 0 ;; *) menu_set LEONUESEN_FRAMEGEN 2 ;; esac ;;
		console) if [[ "${con:-series-s}" == series-s ]]; then menu_set LEONUESEN_CONSOLE series-x; else menu_set LEONUESEN_CONSOLE series-s; fi ;;
		buffers)
			case "${buf:-card}" in
			card) menu_set LEONUESEN_BUFFERS copies ;; copies) menu_set LEONUESEN_BUFFERS ps1 ;; *) menu_set LEONUESEN_BUFFERS card ;;
			esac ;;
		ambient)
			case "${amb:-0.8}" in
			0.6) menu_set VICTORY_AMBIENT 0.8 ;; 0.8) menu_set VICTORY_AMBIENT 1.0 ;;
			1.0) menu_set VICTORY_AMBIENT 1.2 ;; *) menu_set VICTORY_AMBIENT 0.6 ;;
			esac ;;
		restart)
			log "menu: restart"
			: >"$MENU_RESTART"
			menu_stop_game
			return 0 ;;
		quit)
			log "menu: quit"
			menu_stop_game
			return 0 ;;
		*) return 0 ;;
		esac
	done
}

# Watches the keys file while the game runs (menu_watch_start/stop).
MENU_WATCH=""
menu_watch_start() {
	local keys="$DATA_ROOT/run/keys-$$"
	mkdir -p "$DATA_ROOT/run"
	: >"$keys"
	export VICTORY_LAUNCHER_KEYS
	VICTORY_LAUNCHER_KEYS="$(winpath "$keys")"
	(
		local closed=0 now
		tail -n 0 -F "$keys" 2>/dev/null | while IFS= read -r key; do
			[[ "$key" == F1* ]] || continue
			# F1 pressed again while the menu was open (or the key that
			# closed it) does not open it once more.
			now=$(date +%s%N)
			((now - closed > 1500000000)) || continue
			log "menu: F1 pressed in the game"
			menu_show
			closed=$(date +%s%N)
		done
	) &
	MENU_WATCH=$!
	log "F1 in the game's window: the settings menu"
}
menu_watch_stop() {
	[[ -n "$MENU_WATCH" ]] || return 0
	pkill -P "$MENU_WATCH" 2>/dev/null
	kill "$MENU_WATCH" 2>/dev/null
	wait "$MENU_WATCH" 2>/dev/null
	MENU_WATCH=""
	rm -f "$DATA_ROOT/run/keys-$$"
}

# The processor beside it (cpu_line, every 5 s from gpu_monitor_start): all
# cores, the wineserver, and the title's busiest threads by name, in percent
# of one core since the last line. A thread at 100 % is a limit; a
# wineserver near it means Wine's own bookkeeping.
declare -A CPU_WAS=()
cpu_line() {
	local hz now total=0 idle=0 line f tid name t was busy=() pids server=0
	hz=$(getconf CLK_TCK 2>/dev/null || echo 100)
	read -r _ a b c d e f g h _ </proc/stat
	total=$((a + b + c + d + e + f + g + h)); idle=$((d + e))
	local all=""
	if [[ -n "${CPU_WAS[total]:-}" ]] && ((total > CPU_WAS[total])); then
		all=$((100 - 100 * (idle - CPU_WAS[idle]) / (total - CPU_WAS[total])))
	fi
	CPU_WAS[total]=$total; CPU_WAS[idle]=$idle
	now=$(date +%s%N)
	local span=$(((now - ${CPU_WAS[now]:-$now}) / 1000000))
	CPU_WAS[now]=$now
	((span > 0)) || span=5000
	# The wineserver(s).
	local pid
	for pid in $(grep -lx 'wineserver' /proc/[0-9]*/comm 2>/dev/null | cut -d/ -f3); do
		read -r -a st <"/proc/$pid/stat" 2>/dev/null || continue
		t=$((st[13] + st[14])); was=${CPU_WAS[ws$pid]:-$t}; CPU_WAS[ws$pid]=$t
		server=$((server + (t - was) * 100000 / hz / span))
	done
	# The title's threads (the process Wine names victory.exe).
	# The process running victory.exe with the most threads (Wine names
	# processes differently between versions; the launcher's own shells and
	# Proton's script name it in their command lines too, with few threads).
	pids=""
	local most=0 n
	for f in $(grep -l -a 'victory\.exe' /proc/[0-9]*/cmdline 2>/dev/null); do
		pid=${f#/proc/}; pid=${pid%/cmdline}
		n=$(ls "/proc/$pid/task" 2>/dev/null | wc -l)
		((n > most)) && { most=$n; pids=$pid; }
	done
	local rows=()
	for pid in $pids; do
		for f in /proc/"$pid"/task/[0-9]*; do
			tid=${f##*/}
			# Fields after the name, which may hold spaces.
			line=$(sed 's/^.*) //' "$f/stat" 2>/dev/null) || continue
			read -r -a st <<<"$line"
			t=$((st[11] + st[12])); was=${CPU_WAS[t$tid]:-$t}; CPU_WAS[t$tid]=$t
			((t > was)) || continue
			name=$(tr ' ' '_' <"$f/comm" 2>/dev/null)
			rows+=("$(((t - was) * 100000 / hz / span)) ${name:-?}")
		done
	done
	local top
	top=$(printf '%s\n' "${rows[@]}" | sort -rn | head -n 6 | awk '$1 > 0 {printf "%s %d %%, ", $2, $1}' | sed 's/, $//')
	log "cpu: all cores ${all:-?} %, wineserver ${server} %, busiest threads: ${top:-none}"
}

# What the card does while the title runs, every 5 s in the master log
# (amdgpu's own counters): busy, memory busy, clocks, link, memory in use,
# power. A card busy at low clocks or with its link down waits on the bus.
GPU_MONITOR=""
gpu_monitor_start() {
	local dev="" card
	for card in /sys/class/drm/card[0-9]; do
		[[ -r "$card/device/gpu_busy_percent" ]] && { dev="$card/device"; break; }
	done
	[[ -n "$dev" ]] || return 0
	(
		local hw="" b mb sclk mclk pcie vram gtt watts
		for hw in "$dev"/hwmon/hwmon*; do break; done
		while sleep 5; do
			b=$(cat "$dev/gpu_busy_percent" 2>/dev/null)
			mb=$(cat "$dev/mem_busy_percent" 2>/dev/null)
			sclk=$(grep '\*' "$dev/pp_dpm_sclk" 2>/dev/null | awk '{print $2}')
			mclk=$(grep '\*' "$dev/pp_dpm_mclk" 2>/dev/null | awk '{print $2}')
			pcie=$(grep '\*' "$dev/pp_dpm_pcie" 2>/dev/null | sed 's/^[0-9]*: *//; s/ *\*//; s/  */ /g')
			vram=$(awk '{printf "%.1f GiB", $1/1073741824}' "$dev/mem_info_vram_used" 2>/dev/null)
			gtt=$(awk '{printf "%.1f GiB", $1/1073741824}' "$dev/mem_info_gtt_used" 2>/dev/null)
			watts=""
			[[ -n "$hw" && -r "$hw/power1_average" ]] && watts=$(awk '{printf "%.0f W", $1/1000000}' "$hw/power1_average" 2>/dev/null)
			[[ -z "$watts" && -n "$hw" && -r "$hw/power1_input" ]] && watts=$(awk '{printf "%.0f W", $1/1000000}' "$hw/power1_input" 2>/dev/null)
			log "card: busy ${b:-?} %, memory busy ${mb:-?} %, core ${sclk:-?}, memory ${mclk:-?}, PCIe ${pcie:-?}, VRAM ${vram:-?}, GTT ${gtt:-?}${watts:+, $watts}"
			cpu_line
		done
	) &
	GPU_MONITOR=$!
}
gpu_monitor_stop() {
	[[ -n "$GPU_MONITOR" ]] || return 0
	pkill -P "$GPU_MONITOR" 2>/dev/null
	kill "$GPU_MONITOR" 2>/dev/null
	wait "$GPU_MONITOR" 2>/dev/null
	GPU_MONITOR=""
}

# Starts the title, and again as long as the menu asks for a restart.
MENU_RESTART="$DATA_ROOT/run/restart-$$"
# Another game folder, from the start window: the folder, and the title's
# executable in it (the only one, else asked for). Nothing chosen: the folder
# stays as it was.
choose_game() {
	local dir exe="" k
	local -a exes
	dir="$(ui_folder "Spielordner / Game folder")"
	if [[ -z "$dir" || ! -d "$dir" ]]; then
		log "start window: no folder chosen; the game folder stays ${GAME_DIR:-(none)}"
		return 0
	fi
	mapfile -t exes < <(find "$dir" -maxdepth 2 -iname '*.exe' -printf '%s\t%p\n' 2>/dev/null | sort -rn | cut -f2)
	log "start window: folder $dir, executables found: ${#exes[@]}"
	for k in "${exes[@]}"; do log "  $k"; done
	if ((${#exes[@]} == 1)); then
		exe="${exes[0]}"
	elif ((${#exes[@]} > 1)); then
		exe="$(ui_file "Titel-exe / Title executable" "$dir")"
	fi
	if [[ -z "$exe" || ! -f "$exe" ]]; then
		ui_error "In $dir wurde keine ausführbare Datei (.exe) gewählt. Der bisherige Spielordner bleibt.\n\nNo executable chosen; the game folder stays as it was."
		return 0
	fi
	GAME_DIR="$dir"
	TITLE_EXE="$exe"
	save_conf
}

# The start window: the game folder, the shader cache, an update, the
# settings, and "Spielen" or "Messen". Sets LAUNCH (play, diag or quit); false
# if the window did not start (the plain start then).
LAUNCH=""
launcher() {
	local bin="$HERE/bin/leonuesen-menu" out line kv choice k shaders diag=0
	[[ -f "$DIAG_EXE" ]] && diag=1
	while :; do
		shaders=stale
		[[ -n "$GAME_DIR" && -f "$TITLE_EXE" ]] && shaders_current && shaders=current
		local -a args=(--launcher --version "$APP $(version_label "$VERSION")" "GAME_DIR=$GAME_DIR" "TITLE_EXE=$TITLE_EXE"
			"SHADERS=$shaders" "DIAG=$diag" "UPDATE=${UPDATE_TAG:+$(version_label "$UPDATE_TAG")}")
		for k in "${MENU_KEYS[@]}"; do args+=("$k=$(menu_value "$k")"); done
		section "Start window"
		out="$(env -u WAYLAND_DISPLAY "$bin" "${args[@]}" 2>>"$LOG_DIR/menu.log")" || {
			log "start window: it did not start (see $LOG_DIR/menu.log); the plain start instead"
			return 1
		}
		choice=""
		while IFS= read -r line; do
			case "$line" in
			"set "*=*) kv="${line#set }"; menu_set "${kv%%=*}" "${kv#*=}" ;;
			"action "*) choice="${line#action }" ;;
			esac
		done <<<"$out"
		log "start window: ${choice:-closed}"
		case "$choice" in
		play) LAUNCH=play; return 0 ;;
		measure) LAUNCH=diag; return 0 ;;
		update) do_update "$UPDATE_TAG" "$UPDATE_URL" "$UPDATE_SUM" ;;
		folder) choose_game ;;
		logs) (xdg-open "$LOG_DIR" >/dev/null 2>&1 &) ;;
		*) LAUNCH=quit; return 0 ;;
		esac
	done
}

# The title's own graphics settings (its settings.xml in the data folder,
# written by the title itself): LEONUESEN_GRAPHICS=maximal (the default
# from test.22) the lowest values below, =performance sets the low values of Dark VIctory's validated Series S profile
# (scripts/set-low-graphics.ps1 -ReduceSceneDetail: fewer objects and less
# grass at a distance, no damage models, motion blur, particle shadows or
# screen-space water reflections, smaller water reflections, one ambient
# occlusion sample); =game puts back the values the title had before.
# Every draw costs the layer processor time (the frame waits for the
# preparing and for the recording threads, not for the card), so fewer
# objects are more frames. The values first found are kept beside the file
# (settings.xml.leonuesen) and only those keys are touched. Takes effect at
# the next start of the title; before the title has written its settings
# once there is nothing to change.
graphics_preset() {
	local want="${LEONUESEN_GRAPHICS:-maximal}" file
	have python3 || { log "graphics preset: python3 is not installed; the title's settings stay as they are"; return 0; }
	file="$(find "$SAVES" -maxdepth 10 -type f -iname settings.xml 2>/dev/null | while read -r f; do grep -q 'lodScale' "$f" 2>/dev/null && echo "$f"; done | head -n 1)"
	if [[ -z "$file" ]]; then
		log "graphics preset: the title has not written its settings yet (settings.xml under $SAVES); $want applies from the next start"
		return 0
	fi
	python3 - "$file" "$want" <<'PY' 2>&1 | while IFS= read -r line; do log "graphics preset: $line"; done
import json, os, re, sys
path, want = sys.argv[1], sys.argv[2]
low = {
    # (damageModelsEnabled stays as the title has it from test.24: faces
    # showed coloured noise from test.19 on, when the preset turned it off.)
    # (Screen-space reflections and occlusion keep the title's 2 samples and
    # lens flares its quarter size from test.26: with 1 sample and an
    # eighth, lit floors were speckled white, rain and neon light green,
    # and flares came out as large blocks. They cost the card only, which
    # is half idle.)
    # Motion blur wholly off (test.27): also its scale and limit.
    "motionBlur": "false", "motionBlurScale": "0.000000", "motionBlurLimit": "0.000000",
    "rtDynamicShadows": "false", "shadowParticleShadows": "false",
    "waterReflectionResX": "256", "waterReflectionResY": "128", "waterReflectionSSR": "false",
    "grassLod": "0.500000", "lodScale": "0.750000",
    # Small objects culled a little sooner: fewer draws (test.20: 3,600 a
    # frame, each costing the layer processor time).
    "smallCullThreshold": "1.500000",
    # Sharper textures at an angle (roads, floors) for almost nothing: the
    # card was half idle (test.20), the title had 0; 8 from test.24.
    "anisotropicFiltering": "8",
    # The title's compute work on its graphics queue (test.25): each
    # submission of a queue of its own is a flight the layer prepares,
    # lands and waits for (38 a frame in test.24), and the boat that normal
    # play drew half black came and went with the timing between them.
    # LEONUESEN_ASYNC_COMPUTE=1: as the title has it.
    "asyncComputeEnabled": "false",
    # Texture levels the title streams in a frame (test.25; the title had
    # 5, made for 30 frames a second): at 8 to 15 frames the open world
    # stayed blurry and blocky for seconds. 10 is the console's rate a
    # second at 15 frames.
    "maxTexUpgradesPerFrame": "10",
}
if os.environ.get("LEONUESEN_ASYNC_COMPUTE") == "1":
    del low["asyncComputeEnabled"]
# LEONUESEN_GRAPHICS=maximal (the default from test.22): fewer objects
# still. Each draw costs the layer processor time (about 30 ms a frame for
# 1,000 draws in test.20 and test.21), and the open world had 3,000 to 6,000.
if want == "maximal":
    # test.24: lodScale 0.5 and grassLod 0.2 (were 0.6 and 0.3): the
    # shootout of test.23 had 6,000 to 6,700 draws a frame at 9 to 11 frames.
    low.update({"lodScale": "0.500000", "grassLod": "0.200000", "smallCullThreshold": "2.500000",
                "decorationResolutionShift": "2"})
# The F1 menu's own values (test.26, LEONUESEN_CUSTOM=1): each over the
# step chosen (not with "game"). Out of range or unset: the step's value.
custom = os.environ.get("LEONUESEN_CUSTOM") == "1" and want != "game"
if custom:
    for key, name, lo, hi, form in [
        ("lodScale", "LEONUESEN_LOD", 0.3, 1.2, "%.6f"),
        ("grassLod", "LEONUESEN_GRASS", 0.0, 1.0, "%.6f"),
        ("smallCullThreshold", "LEONUESEN_CULL", 0.5, 5.0, "%.6f"),
        ("maxTexUpgradesPerFrame", "LEONUESEN_TEXSPEED", 1, 40, "%d"),
        ("ssroSampleCount", "LEONUESEN_SSRO", 1, 4, "%d"),
        ("anisotropicFiltering", "LEONUESEN_ANISO", 0, 16, "%d"),
    ]:
        try:
            low[key] = form % min(max(float(os.environ.get(name, "")), lo), hi)
        except ValueError:
            pass
    water = os.environ.get("LEONUESEN_WATER", "")
    if water == "high":
        low.update({"waterReflectionResX": "512", "waterReflectionResY": "256", "waterReflectionSSR": "true"})
    elif water == "low":
        low.update({"waterReflectionResX": "256", "waterReflectionResY": "128", "waterReflectionSSR": "false"})
# Pure post effects off where the title has them as a switch; they cost the
# card and change nothing of the scene (film grain made the picture grainy).
effects = re.compile(r"(bloom|depthOfField|dof|chromaticAberration|filmGrain|lensDirt|lightShafts|godRays|sunShafts)", re.I)
side = path + ".leonuesen"
text = open(path, encoding="utf-8", errors="surrogateescape").read()
try:
    kept = json.load(open(side))
except Exception:
    kept = {}
def value(key):
    m = re.search(r"<%s\b[^>]*\bvalue=\"([^\"]*)\"" % key, text)
    return m.group(1) if m else None
def put(key, v):
    global text
    text = re.sub(r"(<%s\b[^>]*\bvalue=\")([^\"]*)(\")" % key, lambda m: m.group(1) + v + m.group(3), text, count=1)
changed = []
if want in ("performance", "maximal"):
    # Keys set by an earlier preset and no longer in it: as the title had them
    # (manualMipBias -0.5 of test.19 read levels of a texture not streamed in
    # yet: a face showed noise).
    for key in [k for k in kept if k not in low and not effects.search(k)]:
        now = value(key)
        if now is not None and now != kept[key]:
            put(key, kept[key])
            changed.append("%s %s->%s (as before)" % (key, now, kept[key]))
        del kept[key]
    for key in sorted(set(re.findall(r"<([A-Za-z_][A-Za-z0-9_]*)\b[^>]*\bvalue=\"true\"", text))):
        if effects.search(key):
            low[key] = "false"
    for key, v in low.items():
        now = value(key)
        if now is None:
            continue
        if key not in kept:
            kept[key] = now
        if now != v:
            put(key, v)
            changed.append("%s %s->%s" % (key, now, v))
    json.dump(kept, open(side, "w"))
elif kept:
    for key, v in kept.items():
        now = value(key)
        if now is not None and now != v:
            put(key, v)
            changed.append("%s %s->%s" % (key, now, v))
    os.remove(side)
# The title's own frame rate (LEONUESEN_TITLE_FPS, from xmem v0.1.2): it
# held itself to 30 (desiredFPS, frameRateLimit), so no profile or setting
# ever went past 30. Default 60: the title then sets the frame interval
# itself, and its own game timing goes with it. =30 as the console has it;
# =game leaves both keys as they are. Independent of the preset above.
fps = os.environ.get("LEONUESEN_TITLE_FPS", "60")
if fps in ("30", "60"):
    for key in ("desiredFPS", "frameRateLimit"):
        now = value(key)
        if now is not None and now != fps:
            put(key, fps)
            changed.append("%s %s->%s (LEONUESEN_TITLE_FPS)" % (key, now, fps))
if changed:
    tmp = path + ".part"
    open(tmp, "w", encoding="utf-8", errors="surrogateescape").write(text)
    os.replace(tmp, path)
print("%s in %s: %s" % (want, path, ", ".join(changed) if changed else "nothing to change"))
# Every setting of the file as it is now, for choosing what more to lower.
print("the title's settings now: " + " ".join("%s=%s" % kv for kv in re.findall(r"<([A-Za-z_][A-Za-z0-9_]*)\b[^>]*\bvalue=\"([^\"]*)\"", text)))
PY
}

play() {
	local rc mode="${1:-}"
	while :; do
		mkdir -p "$DATA_ROOT/run"
		rm -f "$MENU_RESTART"
		( menu_apply; graphics_preset; run_title ${mode:+"$mode"} )
		rc=$?
		[[ -f "$MENU_RESTART" ]] || break
		# A restart asked for as a measuring run says "diag" in the file.
		mode="$(head -c 16 "$MENU_RESTART" 2>/dev/null | tr -cd 'a-z')"
		[[ "$mode" == diag ]] || mode=""
		rm -f "$MENU_RESTART"
		export LEONUESEN_RESTARTED=1
		section "Restart from the F1 menu"
	done
	return "$rc"
}

# ---------------------------------------------------------------------------

main() {
	# The updater up to test.15 started the new AppImage with its own
	# arguments (the tag, the download's and the checksum's addresses): such
	# a start is the start window's.
	if [[ "${1:-}" == v[0-9]* && "${2:-}" == https://* ]]; then
		set --
	fi
	MAIN_ARGS=("$@")
	case "${1:-}" in
	--version) echo "$APP $(version_label "$VERSION")"; exit 0 ;;
	--help | -h) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
	--log) ${PAGER:-less} "$LOG_DIR/master-latest.log"; exit 0 ;;
	esac
	system_report
	case "${1:-}" in
	--update) check_update ;;
	--report) report ;;
	--setup) setup_proton; setup_game force; prebuild ;;
	--prebuild) setup_proton; setup_game; prebuild ;;
	--run) setup_proton; setup_game; prepare; play ;;
	--capture) setup_proton; setup_game; play capture ;;
	--diag) setup_proton; setup_game; prepare; play diag ;;
	"")
		if launcher_possible; then
			find_update || true
			setup_proton
			if launcher; then
				[[ "$LAUNCH" == quit ]] && { log "start window closed; nothing started"; publish_log; exit 0; }
			else
				offer_update
			fi
			setup_game
			prepare
			if [[ "$LAUNCH" == diag ]]; then play diag; else play; fi
		else
			check_update
			setup_proton
			setup_game
			prepare
			play
		fi
		;;
	*) die "unknown option: $1 (see --help)" ;;
	esac
	log "master log: $LOG"
	publish_log
}

main "$@"
