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
export port=$(python3 -c 'import socket;s=socket.socket(type=socket.SOCK_DGRAM);s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" > autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true;wait "$server" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do test ! -p test.fifo || break; sleep .1; done
test -p test.fifo
timeout -k 3s 85s xvfb-run -n 499 -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
endpoint="tw-0.7+udp://127.0.0.1:$port"
start_game() {
    "$1" "$endpoint" --name Runner --no-http --no-cache >game.log 2>&1 &
    game=$!
    trap 'kill "$game" 2>/dev/null || true' EXIT
    for attempt in {1..110}; do
        win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
        if test -n "$win"; then break; fi
        sleep .1
    done
    test -n "$win" || { cat game.log; exit 1; }
    xdotool windowfocus "$win"
    for attempt in {1..90}; do
        if [ "$(grep -Fc "'Runner' entered" server.log)" -ge "$2" ]; then break; fi
        sleep .1
    done
    test "$(grep -Fc "'Runner' entered" server.log)" -ge "$2"
    sleep .8
}
press() { xdotool key "$1"; sleep .6; }
console() { xdotool type --delay 24 -- "$1"; sleep .35; press Return; }
snap() { if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-$1.png"; fi; }
start_game "$1" 1
press F1
console 'cl_smooth_zoom_time 0; zoom -10'
press F1
sleep .6
snap far
press F1
console 'cl_overlay_entities 100'
press F1
sleep .6
snap entities
press F1
if test "${RIVIVE_FAST_CONSOLE:-0}" = 1; then
    # No frame delays between commands. The second zoom must be rejected
    # before we change the limit, even when two Enters land in one frame.
    for line in 'cl_overlay_entities 0' 'zoom -28' 'zoom -42' 'cl_limit_max_zoom_level 0' 'zoom -42'; do
        xdotool type --delay 1 -- "$line"
        xdotool key --delay 1 Return
    done
    sleep .6
else
    console 'cl_overlay_entities 0; zoom -28; zoom -42; cl_limit_max_zoom_level 0; zoom -42'
fi
press F1
sleep .5
snap maximum
press F1
console 'zoom; reset cl_limit_max_zoom_level'
console 'bind h "zoom -10"'
press F1
press h
sleep .5
snap bound
press F1
console dump_local_console
console quit
wait "$game"
trap - EXIT
python3 - <<'CHECK'
import json, re
from pathlib import Path
data=next(Path("data/rivive/dumps").glob("local_*.txt")).read_text()
levels = [float(n) for n in re.findall(r'^zoom +(-?[0-9.]+) +×', data, re.M)]
assert levels == [-10.,-28.,-28.,-42.,10.], (levels,data[-600:])
profile = json.loads(Path("cfg/rivive/settings.json").read_text())
assert profile["cl_limit_max_zoom_level"] == 1
assert 17 < profile["zoom"] < 18
print("Zoom limits, reset and key binding verified on Tutorial")
CHECK
GUI
