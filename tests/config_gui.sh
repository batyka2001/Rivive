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
mkdir -p cfg/rivive/presets
cat >cfg/rivive/flight.cfg <<'PROFILE'
# Two profiles, one file name with spaces, and a quoted chain of actions.
exec "presets/air pair.cfg"
snd_volume 9; reset snd_volume; snd_game_volume 24
inp_mousesens "4"
cl_hud_scale 135
bind h "+toggle cl_hud_scale 190 135; +toggle snd_gun 0 1; +toggle cl_default_zoom 13 10"
bind g "toggle cl_antiping_weapons 0 1; toggle cl_antiping_preinput 0 1"
PROFILE
printf 'cl_dummy_resetonswitch 2\ncl_dummy_restore_weapon 0\n' >"cfg/rivive/presets/air pair.cfg"
printf 'exec cycle.cfg\nsnd_chat_volume 41\n' >cfg/rivive/cycle.cfg
export port=$(python3 -c 'import socket;s=socket.socket(type=socket.SOCK_DGRAM);s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" > autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true;wait "$server" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do test ! -p test.fifo || break; sleep .1; done
test -p test.fifo
timeout -k 3s 85s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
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
press() { xdotool key "$1"; sleep .28; }
console() { xdotool type --delay 27 -- "$1"; press Return; }
start_game "$1" 1
press F1
console 'exec cycle.cfg'
console 'exec flight.cfg'
console 'cl_hud_scale 165; reset cl_hud_scale'
console 'dump_local_console'
grep -hF 'cycle.cfg · 1 · recursive exec' data/rivive/dumps/local_*.txt
grep -hE '^cl_hud_scale +165$' data/rivive/dumps/local_*.txt
console exit
wait "$game"
python3 - <<'PY'
import json
p=json.load(open("cfg/rivive/settings.json"))
assert p["cl_dummy_restore_weapon"]==0 and p["cl_dummy_resetonswitch"]==2
assert (p["snd_volume"],p["snd_chat_volume"],p["snd_game_volume"])==(30,41,24)
assert p["sensitivity"]==.04 and p["cl_hud_scale"]==135
assert p["binds"]["g"].startswith("toggle cl_antiping_weapons")
assert p["binds"]["h"].startswith("+toggle cl_hud_scale")
PY
mv cfg/rivive/flight.cfg cfg/rivive/unused.cfg
start_game "$1" 2
press g
xdotool keydown h
sleep .65
import -window "$win" held.png
xdotool keyup h
sleep .65
import -window "$win" released.png
if test -n "${capture:-}"; then
    cp held.png "${capture%.png}-held.png"
    cp released.png "$capture"
fi
python3 - <<'FRAME'
from PIL import Image,ImageChops,ImageStat
a,b=[Image.open(f).convert("RGB") for f in ("held.png","released.png")]
def hud_width(frame):
    bg=Image.new('RGB',frame.size,frame.getpixel((0,0)))
    x,_,right,_=ImageChops.difference(frame,bg).crop((0,0,125,160)).getbbox()
    return right-x
print("HUD width while held and after release",hud_width(a),hud_width(b))
assert hud_width(a)>1.2*hud_width(b)
assert ImageStat.Stat(ImageChops.difference(a,b).convert("L")).mean[0]>8
FRAME
press F1
console dummy_connect
sleep 1.8
console 'cl_dummy 1; reset cl_dummy'
console 'cl_dummy_hammer 1; reset cl_dummy_hammer'
console 'cl_dummy_copy_moves 1; reset cl_dummy_copy_moves'
console 'cl_antiping_weapons; cl_antiping_preinput'
console 'cl_default_zoom; cl_hud_scale; snd_gun'
console 'inp_mousesens 100000'
press F1
xdotool keydown ctrl
press F1
xdotool keyup ctrl
sleep .3
press Left
press Escape
press F1
console 'inp_mousesens'
console dump_local_console
console exit
wait "$game"
python3 - <<'PY'
from pathlib import Path
import json
last=sorted(Path("data/rivive/dumps").glob("local_*.txt"))[-1].read_text()
print(last)
assert "inp_mousesens  99999" in last
for key in ("cl_dummy","cl_dummy_hammer","cl_dummy_copy_moves"):
    assert f"{key}  1" in last and f"{key}  0" in last
p=json.load(open("cfg/rivive/settings.json"))
assert p["sensitivity"]==999.99, p["sensitivity"]
for k,v in {"cl_antiping_weapons":0,"cl_antiping_preinput":0,"cl_default_zoom":10,"cl_hud_scale":135,"snd_gun":1}.items():
    assert p[k]==v and f"{k}  {v}" in last,(k,p[k],v)
PY
GUI
