#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
export fixture="$(realpath tests/fixtures/ddnet7_81a2cb137.demo)"
export maps="$(realpath tests/fixtures)"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"

timeout -k 3s 85s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" --name Runner --maps "$maps" >game.log 2>&1 &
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
console 'editor_new DemoTest 36 16'
press F5
sleep 2
press F1
console 'record sample'
sleep 2.4
console stoprecord
test -s data/rivive/demos/sample.demo
press F1
press Escape
press ctrl+d
sleep .5
press Escape
press F1
console 'play sample'
console demo_play
console 'demo_seek 0.4'
console demo_slice_start
console 'demo_seek 2'
console demo_slice_end
console 'demo_clip marked nochat'
console dump_local_console
grep -hE 'demo_slice_|Clip saved' data/rivive/dumps/local_*.txt
test -s data/rivive/demos/marked.demo
press F1
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
# Clear both marks and create a second interval via the timeline buttons.
xdotool mousemove --window "$win" 933 760 click 3
sleep .2
xdotool mousemove --window "$win" 977 760 click 3
sleep .2
click 385 733
click 933 760
click 790 733
click 977 760
press F1
console 'demo_clip buttons'
test -s data/rivive/demos/buttons.demo
console disconnect
# The native 0.7 fixture lasts exactly 6.96 s. Inspect real winit key
# events, the captured mouse drag and console output on the private display.
cp "$fixture" data/rivive/demos/native.demo
console 'play native'
sleep .8
press F1
press period
press 5
press Up
press shift+Left
press Right
press F1
console demo_status
console dump_local_console
grep -hE '^demo [0-9]' data/rivive/dumps/local_*.txt
grep -hqE '^demo 4[.]48/6[.]96 s +tick [0-9]+ +1[.]25x +skip 1 s +paused' data/rivive/dumps/local_*.txt
press F1
press ctrl+Right
press comma
press period
press Home
xdotool mousemove --window "$win" 300 733 mousedown 1
sleep .25
xdotool mousemove --window "$win" 640 733
sleep .25
xdotool mouseup 1
sleep .25
press F1
console demo_status
console dump_local_console
grep -hE '^demo [0-9]' data/rivive/dumps/local_*.txt
grep -hqE '^demo 3[.]48/6[.]96 s +tick [0-9]+ +1[.]25x +skip 1 s +paused' data/rivive/dumps/local_*.txt
press F1
press c
press F1
console 'editor_new Unsaved 36 16'
press 2
click 524 524
press F1
console quit
kill -0 "$game"
press F1
console exit
wait "$game"
GUI
