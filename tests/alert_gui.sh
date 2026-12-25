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
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 0\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" > autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true;wait "$server" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do test ! -p test.fifo || break; sleep .1; done
test -p test.fifo
timeout -k 3s 60s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" "127.0.0.1:$port" --name Runner >game.log 2>&1 &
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
sleep 1.5
press F1
console 'record notices'
press F1
printf 'server_alert Please finish the current run.\n' >test.fifo
sleep 1
press Tab
sleep .4
import -window "$win" live.png
sleep 4.5
import -window "$win" hint.png
if test -n "${capture:-}"; then cp hint.png "$capture"; fi
press Escape
sleep 1.4
import -window "$win" dismissed.png
printf 'mod_alert 0 This is a moderator message.\n' >test.fifo
sleep .6
import -window "$win" moderator.png
press F1
console stoprecord
console dump_local_console
grep -hF '[server_alert] Please finish' data/rivive/dumps/local_*.txt
grep -hF '[moderator_alert] This is a moderator' data/rivive/dumps/local_*.txt
console exit
wait "$game"
test -s data/rivive/demos/notices.demo
python3 - <<'PY'
from PIL import Image
def red(filename):
    im=Image.open(filename+'.png').convert('RGB')
    w,h=im.size
    band=im.crop((w//8,h//8,7*w//8,h//4))
    return sum(1 for r,g,b in getattr(band,"get_flattened_data",band.getdata)() if r>210 and g<110 and b<110)
counts=[red(name) for name in ('live','hint','dismissed','moderator')]
print(counts)
assert min(counts[0],counts[1],counts[3])>counts[2]+300
PY
GUI
if test "${DDNET_VIDEO_CHECK:-0}" = 1; then
    common=(--video-size 480x270 --video-fps 4 --no-video-hud --no-video-chat --no-video-sound)
    "$binary" --render-demo data/rivive/demos/notices.demo visible.mp4 "${common[@]}"
    "$binary" --render-demo data/rivive/demos/notices.demo hidden.mp4 "${common[@]}" --no-video-alerts
    for video in visible hidden; do
        ffmpeg -v error -ss 2 -i "$video.mp4" -frames:v 1 "$video.png"
    done
    python3 - <<'PY'
from PIL import Image
def red(name):
    im=Image.open(name+".png").convert("RGB").crop((40,32,440,70))
    return sum(1 for r,g,b in getattr(im,"get_flattened_data",im.getdata)() if r>170 and g<130 and b<130 and r-g>70)
print("Video alert pixels",red("visible"),red("hidden"))
assert red("visible")>red("hidden")+30
PY
fi
