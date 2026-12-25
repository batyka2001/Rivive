#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
export layout="$(realpath assets/touch_controls.json)"
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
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
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
sleep .7
press() { xdotool key "$1"; sleep .22; }
click() { xdotool mousemove --window "$win" "$1" "$2"; sleep .1; xdotool click 1; sleep .12; }
console() { xdotool type --delay 22 -- "$1"; press Return; }
press F1
console 'cl_touch_controls 1'
console 'inp_controller_enable 1'
console 'controller_list'
console 'inp_controller_enable 0'
mkdir -p cfg/rivive
python3 - "$layout" <<'PY'
import json, sys
data = json.load(open(sys.argv[1]))
data["touch-buttons"].pop()
with open("cfg/rivive/touch_controls.json", "w") as file:
    json.dump(data, file)
PY
console touch_reload
printf '{"direct-touch-ingame":"invalid"}' > cfg/rivive/touch_controls.json
console touch_reload
console touch_default
grep -q invalid cfg/rivive/touch_controls.json
console 'editor_new Effects 36 16'
press F5
sleep 2.5
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press F1
console status
console dump_local_console
cat data/rivive/dumps/local_*.txt >dump
grep -F 'cl_touch_controls  1' dump
grep -F 'Touch buttons · 18' dump
grep -F 'invalid direct-touch-ingame' dump
grep -F 'Touch buttons · 19' dump
grep -E '[1-9][0-9]* snapshots .* 0 resyncs' dump
grep -F 'Rivive Vulkan:' game.log
# Exiting via SIGTERM would skip Local::drop and leave the practice server running.
server=$(pgrep -P "$game" -x DDNet-Server | head -1)
dir=$(readlink "/proc/$server/cwd")
test -n "$server" && test -d "$dir"
console exit
wait "$game"
test ! -d "$dir"
test ! -e "/proc/$server"
GUI
