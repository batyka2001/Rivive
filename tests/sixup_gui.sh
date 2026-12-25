#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
parts_root="$PWD/assets/skins7"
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

# A custom part name travels over the network and into the recording.
mkdir -p data/rivive/skins7/body
cp "$parts_root/body/fox.png" data/rivive/skins7/body/riverfox.png
python3 - "$parts_root/fox.json" <<'PROFILE'
import json,sys
profile=json.load(open(sys.argv[1]))
profile["skin"]["body"]["filename"]="riverfox"
with open("data/rivive/skins7/LocalFox.json","w") as target:
    json.dump(profile,target)
PROFILE

export port=$(python3 -c 'import socket;s=socket.socket(type=socket.SOCK_DGRAM);s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" > autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true;wait "$server" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do test ! -p test.fifo || break; sleep .1; done
test -p test.fifo
timeout -k 3s 60s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
endpoint="tw-0.7+udp://127.0.0.1:$port"
"$1" --info "$endpoint" | grep -F Tutorial
"$1" "$endpoint" --name Runner --skin brownbear --skin7 LocalFox --dummy-skin7 bluekitty --no-http --no-cache >game.log 2>&1 &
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
press() { xdotool key "$1"; sleep .32; }
console() { xdotool type --delay 36 -- "$1"; press Return; }
for attempt in {1..100}; do
    grep -Fq "'Runner' entered" server.log && break
    sleep .1
done
grep -F "'Runner' entered" server.log
sleep 1
press F1
console 'record sixup'
console 'dummy_connect'
sleep 1.6
console 'cl_dummy 1'
console 'server_info'
console 'emote 2'
console 'status'
press F1
xdotool keydown d
sleep .4
xdotool keyup d
sleep .2
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press F1
console 'cl_dummy 0'
printf 'sv_vote_kick 0\nsv_vote_spectate 0\nsv_vote_kick_min 3\n' >test.fifo
sleep .5
console 'server_info'
press F1
press v
press F7
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-votes.png"; fi
press Escape
press F1
console 'team -1'
sleep .5
console status
console stoprecord
console dump_local_console
cat data/rivive/dumps/local_*.txt > output.txt
grep -E '^Recording +.*/sixup[.]demo$' output.txt || { cat output.txt; exit 1; }
grep -F 'Demo saved' output.txt || { cat output.txt; exit 1; }
grep -E '^cl_dummy +1$' output.txt
grep -F 'Votes    kick true    minimum 0    spectate true' output.txt
grep -F 'Votes    kick false    minimum 3    spectate false' output.txt
grep -E '^Online +tw-0.7.*Tutorial +Runner \(2\) +· +[1-9][0-9]* snapshots +· +0 resyncs' output.txt
grep -E '^Online +tw-0.7.*Tutorial +Runner +· +[1-9][0-9]* snapshots +· +0 resyncs' output.txt
grep -F 'Runner' server.log
console exit
wait "$game"
test -s data/rivive/demos/sixup.demo
"$1" --demo-info data/rivive/demos/sixup.demo | grep -F Tutorial | grep -F "0.7 802f1be60a05665f"
GUI

if test "${DDNET_VIDEO_CHECK:-0}" = 1; then
    common=(--video-size 640x360 --video-fps 2 --video-crf 0 --no-video-hud --no-video-chat --no-video-sound)
    for mode in original missing restored; do
        if test "$mode" = missing; then mv data/rivive/skins7/body/riverfox.png saved.png; fi
        if test "$mode" = restored; then mv saved.png data/rivive/skins7/body/riverfox.png; fi
        "$binary" --render-demo data/rivive/demos/sixup.demo "$mode.mp4" "${common[@]}"
        # A spawn effect or the Dummy may completely obscure the main tee
        # in a single frame. Compare all samples of the first five seconds.
        ffmpeg -v error -i "$mode.mp4" -frames:v 10 -pix_fmt rgb24 -f rawvideo "$mode.rgb"
    done
    python3 - <<'VIDEO'
from pathlib import Path
original=Path("original.rgb").read_bytes()
assert len(original)==10*640*360*3
def changed(name):
    image=Path(name+".rgb").read_bytes()
    assert len(image)==len(original)
    return sum(abs(x-y)>12 for x,y in zip(original,image))
missing, restored=changed("missing"), changed("restored")
print("Changed RGB channels after removal and restoration",missing,restored)
assert missing>restored+200
VIDEO
fi
