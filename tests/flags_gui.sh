#!/usr/bin/env bash
# Optional Teeworlds 0.7 CTF camera test. No input goes to the user's display.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
server=$(realpath "${TEEWORLDS_SERVER:?set TEEWORLDS_SERVER}")
map=$(realpath "${TEEWORLDS_MAPS:?set TEEWORLDS_MAPS}/ctf1.map")
if test -n "${2:-}"; then export capture="$(realpath -m "$2")"; fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
mkdir maps
cp "$map" maps/
export port=$(python3 -c 'import socket;s=socket.socket(type=socket.SOCK_DGRAM);s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
printf 'add_path $CURRENTDIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_map ctf1\nsv_gametype ctf\nsv_spamprotection 0\nsv_port %s\n' "$port" >autoexec.cfg
"$server" >server.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true;wait "$pid" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do grep -q '0.7 802f1be60a05665f' server.log && break; sleep .1; done
grep -q '0.7 802f1be60a05665f' server.log
timeout -k 3s 70s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" "tw-0.7+udp://127.0.0.1:$port" --name Runner --no-http --no-cache >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
press() { xdotool key "$1"; sleep .4; }
console() { xdotool type --delay 35 -- "$1"; press Return; }
shot() { if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-$1.png"; fi; }
sleep 2
press F1
console 'team spec'
console 'bind j "spectate blue"'
press F1
sleep .5
press Escape
shot menu
press Escape
xdotool keydown Shift_R
sleep .35
press Right
shot picker
xdotool keyup Shift_R
sleep .7
shot red
press F1
console status
press F1
press j
sleep .4
shot blue
press F1
console status
console 'spectate -1'
console status
console dump_local_console
cat data/rivive/dumps/local_*.txt > output.txt
grep -E '^Spectating +Red flag' output.txt || { tail -30 output.txt; exit 1; }
grep -E '^Spectating +Blue flag' output.txt
grep -E '^Spectating +Free view' output.txt
test "$(grep -c '0 resyncs' output.txt)" -ge 3
console exit
wait "$game"
GUI
