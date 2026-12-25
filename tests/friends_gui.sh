#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
test -x "$binary" || exit 1
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
mkdir -p "$XDG_CONFIG_HOME/rivive"
printf '{"cl_refresh_rate":60,"br_max_requests":0}\n' >"$XDG_CONFIG_HOME/rivive/settings.json"

timeout -k 3s 85s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" --mute >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
sleep 1.4
press() { xdotool key "$1"; sleep .25; }
click() { xdotool mousemove --window "$win" "$1" "$2"; sleep .15; xdotool click 1; sleep .2; }
console() { xdotool type --delay 35 -- "$1"; press Return; }
# Typing menu shortcuts inside the nickname field must not leave the menu.
click 643 715
press ctrl+a
xdotool type --delay 70 -- 'speed'
press Escape
press F2
sleep .5
press ctrl+f
press Tab
xdotool type --delay 65 -- 'Sample'
press Tab
xdotool type --delay 65 -- 'Blue'
press Return
press Tab
press Tab
xdotool type --delay 65 -- 'ClanOnly'
press Return
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press Delete
press Escape
press Escape
press F3
press F1
console 'friends'
console 'ui_page'
console 'ui_toolbox_page'
console dump_local_console
cat data/rivive/dumps/local_*.txt
console quit
wait "$game"
python3 - <<'PY'
from pathlib import Path
import json
s=json.loads(Path('cfg/rivive/settings.json').read_text())
assert s["name"]=="speed",s.get("name")
assert ["Sample","Blue"] in s["friends"] and ["","ClanOnly"] in s["friends"],s["friends"]
assert s["ui_page"]==8 and s["ui_toolbox_page"]==2
PY
GUI
