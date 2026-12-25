#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
test -x "$binary" || exit 1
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
# The supplied fixture has no map payload. Split after the tag for tick
# 362. Continue writing in uneven pieces while interacting with the player.
python3 - "$fixture" <<'WRITER' &
import os, sys, time
from pathlib import Path
data = Path(sys.argv[1]).read_bytes()
assert len(data)==19854
first = bytearray(data[:17780])
first[152:156] = bytes(4)
first[176:436] = bytes(260)
with open("watch.demo", "wb", buffering=0) as f:
    f.write(first)
    Path("ready").touch()
    for _ in range(650):
        if Path("start").exists(): break
        time.sleep(.05)
    for i in range(len(first),len(data),19):
        if Path("finish").exists():
            f.write(data[i:])
            break
        f.write(data[i:i+19])
        time.sleep(.12)
    f.seek(0)
    f.write(data[:436])
WRITER
writer=$!
for attempt in {1..90};do test ! -e ready || break;sleep .1;done
test -e ready
"$1" --play watch.demo --name Runner --maps "$maps" >game.log 2>&1 &
game=$!
trap 'kill "$game" "$writer" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
touch start
sleep .95
press() { xdotool key "$1"; sleep .22; }
click() { xdotool mousemove --window "$win" "$1" "$2"; sleep .1; xdotool click 1; sleep .12; }
console() { xdotool type --delay 22 -- "$1"; press Return; }
press period
press Home
press F1
console demo_status
console dump_local_console
grep -hE '^demo ' data/rivive/dumps/local_*.txt
grep -hqE '^demo 0[.]00/.*paused  delayed' data/rivive/dumps/local_*.txt
press F1
click 970 733
xdotool mousemove --window "$win" 764 105
sleep .25
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press F1
console demo_status
console dump_local_console
grep -hqE '^demo .*  1x .*playing  live' data/rivive/dumps/local_*.txt
console demo_live
touch finish
wait "$writer"
sleep .4
press F1
press End
press F1
console demo_status
console dump_local_console
grep -hE '^demo ' data/rivive/dumps/local_*.txt |tail -3
grep -hqE '^demo 6[.]96/6[.]96 s  tick 496 .*paused$' data/rivive/dumps/local_*.txt
console quit
wait "$game"
GUI
