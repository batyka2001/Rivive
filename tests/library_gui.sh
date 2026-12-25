#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"

# Only disposable demo headers. Never change a real recording or open a desktop folder.
mkdir -p bin data/rivive/demos/auto/race
printf '#!/bin/sh\nprintf "%%s" "$1" > "$HOME/opened"\n' > bin/xdg-open
chmod +x bin/xdg-open
export PATH="$work/bin:$PATH"
python3 - <<'PY'
import os, pathlib, struct
root = pathlib.Path("data/rivive/demos")
for i, (stem, map_name, sec, markers) in enumerate([
        ("Run2", "Tutorial", 95, 3), ("Run10", "Kobra", 28, 0),
        ("auto/Practice", "Just Fly", 327, 1), ("auto/race/Race", "Sunny Side Up", 240, 5)]):
    path = root / (stem+".demo")
    data = struct.pack(">7sB64s64sII8sI20sI", b"TWDEMO", 6, b"0.6", map_name.encode(),
                       0, 0, b"client", sec, b"2026-12-19_11-00-00", markers)
    path.write_bytes(data + bytes(256) + bytes.fromhex("6be6da4acebd380c9b5b1289c842d780") + bytes(range(32)))
    os.utime(path,(1797631200+i*120,)*2)
PY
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
press F8
press F3
sleep .5
click 542 96
click 712 209
sleep .5
click 712 209
press Home
press F5
sleep .6
xdotool mousemove --window "$win" 55 36
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press F6
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-details.png"; fi
press Escape
press F4
press Up
press Right
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-export.png"; fi
press Escape
press Tab
press Tab
xdotool type --delay 35 Run2
sleep .4
click 738 715
sleep .35
test "$(cat opened)" = "$HOME/data/rivive/demos"
press F2
press ctrl+a
xdotool type --delay 35 Run10
press Return
test -s data/rivive/demos/Run2.demo
press ctrl+a
xdotool type --delay 36 Renamed
press Return
sleep .45
test -s data/rivive/demos/Renamed.demo
test ! -e data/rivive/demos/Run2.demo
press Delete
press Escape
test -s data/rivive/demos/Renamed.demo
press Delete
press Return
sleep .5
test ! -e data/rivive/demos/Renamed.demo
test -s data/rivive/demos/Run10.demo
press Escape
press F1
console quit
wait "$game"
python3 - <<'PY'
import json
prefs=json.load(open("cfg/rivive/settings.json"))
assert [prefs[k] for k in ("br_demo_sort","br_demo_sort_order","br_demo_fetch_info")]==[1,1,1]
PY
GUI
