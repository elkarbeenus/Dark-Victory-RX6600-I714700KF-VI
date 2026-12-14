#!/usr/bin/env bash
# Hands-off larp standing run: start, press Enter on the start screen, measure N seconds in game, then end larp.
# Usage: stand.sh <label> <seconds> [larp args, e.g. --console series-s]
# (log copy: home/play-<label>.log, summary: <label>.txt; ends larp itself after <seconds>)
here="$(cd "$(dirname "$0")" && pwd -P)"; cd "$here"
label=$1 secs=${2:-180}; shift 2 || true; LARP_ARGS=("$@")
pgrep -f '[v]ictory\.exe' >/dev/null && { echo "victory runs"; exit 1; }
pgrep -f '[l]arp\.exe' >/dev/null && { echo "larp runs"; exit 1; }
./start.sh "${LARP_ARGS[@]}" > launch.out 2>&1 &
draws() { sed 's/\x1b\[[0-9;]*m//g' home/play.log 2>/dev/null | grep ' fps, ' | tail -1 | grep -o '[0-9]* draws/frame' | cut -d' ' -f1; }
for i in $(seq 1 120); do sleep 5; W=$(xdotool search --name LarpCity 2>/dev/null | head -1); [ -n "$W" ] && break; done
sleep 20
t0=$(date +%s)
until [ "$(draws)" -gt 300 ] 2>/dev/null; do
  [ $(( $(date +%s) - t0 )) -gt 600 ] && { echo "no game scene after 10 min"; pkill -f 'Larp\\bin\\larp\.exe'; exit 1; }
  W=$(xdotool search --name LarpCity 2>/dev/null | head -1); [ -n "$W" ] && xdotool key --window "$W" Return
  sleep 8
done
start=$(date -u +%H:%M:%S); echo "in game at $start (UTC)"
sleep $((secs/2)); spectacle -b -n -f -o "$here/shot-$label.png" >/dev/null 2>&1; sleep $((secs - secs/2))
pkill -f 'Larp\\bin\\larp\.exe'; sleep 5
cp home/play.log "home/play-$label.log"
./sum.sh "home/play-$label.log" | awk -v s="$start" '$1 >= s' > "$label.txt"
wc -l < "$label.txt"
