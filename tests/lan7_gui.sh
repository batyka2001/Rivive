#!/usr/bin/env bash
# Discover a dual-protocol server or a native 0.7 server in an isolated GUI.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export RIVIVE_VANILLA="${RIVIVE_VANILLA:-0}"
if test "$RIVIVE_VANILLA" = 1; then
    server=$(realpath "${TEEWORLDS_SERVER:?set TEEWORLDS_SERVER}")
    map=$(realpath "${TEEWORLDS_MAPS:?set TEEWORLDS_MAPS}/ctf1.map")
else
    server=$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")
fi
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
mkdir -p "$XDG_CONFIG_HOME/rivive"
printf '{"cl_refresh_rate":60,"ui_page":7,"br_max_requests":0}\n' >"$XDG_CONFIG_HOME/rivive/settings.json"
port=$(python3 - <<'PY'
import socket
with socket.socket(type=socket.SOCK_DGRAM) as sock:
    for port in range(8310, 8302, -1):
        try:
            sock.bind(("127.0.0.1", port))
        except OSError:
            continue
        print(port)
        break
    else:
        raise SystemExit("No free DDNet LAN port")
PY
)
export port
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
if test "$RIVIVE_VANILLA" = 1; then
    mkdir maps
    cp "$map" maps/
    printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_name RiviveLAN%s\nsv_map ctf1\nsv_gametype ctf\nsv_port %s\n' "$port" "$port" >autoexec.cfg
else
    printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_name RiviveLAN%s\nsv_skill_level 2\nsv_hostname lan.example\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" "$port" >autoexec_server.cfg
fi
"$server" >server.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" || true; rm -rf -- "$work"' EXIT
ready() { test -p test.fifo || grep -q '0.7 802f1be60a05665f' server.log; }
for attempt in {1..75}; do ready && break; sleep .1; done
ready || { cat server.log; exit 1; }
cat >window.sh <<'GUI'
set -eu
unset WAYLAND_DISPLAY WAYLAND_SOCKET
"$1" --mute --bindaddr 127.0.0.1 --no-cache --no-http >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
press() { xdotool key "$1"; sleep .32; }
console() { xdotool type --delay 30 -- "$1"; press Return; }
sleep 1
press F2
sleep 1.4
xdotool type --delay 60 -- "RiviveLAN$port"
press ctrl+p
press F7
sleep .5
press ctrl+d
press F5
sleep 1.4
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press Return
press Return
sleep 2
press F1
console status
console server_info
console dump_local_console
cat data/rivive/dumps/local_*.txt >output.txt
grep -E '0[.]7 +[A-Za-z]+ +players 1 +watching 0' output.txt || { cat output.txt; exit 1; }
grep -F "Online   tw-0.7+udp://127.0.0.1:$port" output.txt || { cat output.txt; exit 1; }
if test "$RIVIVE_VANILLA" = 1; then
    grep -F 'score points' output.txt
else
    grep -F 'host lan.example    skill 2    score time' output.txt
fi
console exit
wait "$game"
grep -F "tw-0.7+udp://127.0.0.1:$port" "$XDG_CONFIG_HOME/rivive/settings.json" >/dev/null
touch passed
GUI
if test "${RIVIVE_GAMESCOPE:-0}" = 1; then
    timeout -k 3s 70s gamescope --backend headless -W 1440 -H 900 -w 1440 -h 900 -r 120 -- bash window.sh "$binary"
else
    timeout -k 3s 70s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash window.sh "$binary"
fi
test -f passed
