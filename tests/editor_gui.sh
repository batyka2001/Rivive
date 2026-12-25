#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"

timeout -k 3s 60s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" --name Runner >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win"
xdotool windowfocus "$win"
sleep .7
press() { xdotool key "$1"; sleep .22; }
click() { xdotool mousemove --window "$win" "$1" "$2"; sleep .1; xdotool click 1; sleep .12; }
console() { xdotool type --delay 22 -- "$1"; press Return; }
press F1
console 'editor_new Portal 36 16'
press 2
# Channel 2, entrance (9,12), exit (24,12), then speedup (12,4).
click 237 622
click 524 524
click 171 192
click 899 524
press 3
click 599 324
press ctrl+z
press ctrl+z
press ctrl+y
press ctrl+y
press ctrl+s
test -s data/rivive/maps/Portal.map
press Escape
press F1
console 'editor Portal'
press F5
sleep 2.5
press F1
console ping
sleep .4
console net_stats
console dump_local_console
grep -h 'Server RTT' data/rivive/dumps/local_*.txt
press F1
xdotool keydown d
sleep 2.4
xdotool keyup d
# A straight run without the portal takes 1660 ms. The portal skips 15 tiles.
shopt -s nullglob
records=(data/rivive/ghosts/best_*_0000000???.gho)
test "${#records[@]}" -eq 1
echo "Portal finish: ${records[0]##*_}"
press Escape
press ctrl+d
sleep .3
press Escape
press Escape
wait "$game"
GUI
