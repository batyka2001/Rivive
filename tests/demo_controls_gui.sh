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

cat >window.sh <<'GUI'
set -euo pipefail
unset WAYLAND_DISPLAY WAYLAND_SOCKET
"$1" --play "$fixture" --name Runner --maps "$maps" >game.log 2>&1 &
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
press period
press Home
click 933 760
press End
click 977 760
press 5
click 800 697
press 9
press F1
console cl_demo_keyboard_shortcuts
console demo_status
console 'demo_clip6 1 4 legacy-f1 nochat'
"$1" --demo-info data/rivive/demos/legacy-f1.demo |grep -E 'Tutorial .*0[.]6 '
console demo_status
console dump_local_console
grep -hqE 'cl_demo_keyboard_shortcuts +0$' data/rivive/dumps/local_*.txt
grep -hE '^demo 3[.]48/6[.]96 .*paused$' data/rivive/dumps/local_*.txt
press F1
click 800 697
xdotool mousemove --window "$win" 220 100
sleep .3
# Headless Gamescope presents Vulkan frames outside the X11 pixmap.
if test "${RIVIVE_GAMESCOPE:-0}" != 1; then
import -window "$win" shown.png
if test -n "${capture:-}"; then cp shown.png "${capture%.png}-selection.png"; fi
press Escape
sleep .3
import -window "$win" hidden.png
press 4
press Escape
sleep .25
import -window "$win" restored.png
python3 - <<'PY'
from PIL import Image,ImageChops,ImageStat
def panel(s):
    return Image.open(s+".png").convert("RGB").crop((285,680,975,780))
def diff(a,b):
    return sum(ImageStat.Stat(ImageChops.difference(panel(a),panel(b))).mean)/3
print("Hide and restore",diff("shown","hidden"),diff("shown","restored"))
assert diff("shown","hidden")>25 and diff("shown","restored")<6
PY
fi
click 910 697
xdotool type --delay 65 -- 'legacy-ui'
click 670 398
press Return
sleep .5
"$1" --demo-info data/rivive/demos/legacy-ui.demo |grep -E 'Tutorial .*0[.]6 '
click 910 697
press Escape
test ! -e data/rivive/demos/ddnet7_81a2cb137-cut.demo
click 910 697
xdotool type --delay 65 -- 'clip-test'
click 455 398
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
press Return
sleep .5
test -s data/rivive/demos/clip-test.demo
"$1" --demo-info data/rivive/demos/clip-test.demo |grep -E 'Tutorial .*0[.]7 '
cp data/rivive/demos/clip-test.demo saved
click 910 697
xdotool type --delay 65 -- 'clip-test'
press Return
cmp saved data/rivive/demos/clip-test.demo
xdotool keydown ctrl
sleep .3
xdotool key a keyup ctrl
sleep .15
xdotool type --delay 65 -- 'clip-second'
click 455 433
click 773 508
sleep .5
test -s data/rivive/demos/clip-second.demo
test "$(stat -c %s saved)" -lt "$(stat -c %s data/rivive/demos/clip-second.demo)"
if test "${DDNET_VIDEO_CHECK:-0}" = 1; then
    press Left
    press Left
    press Down
    press Left
    press Left
    press Left
    press Return
    for i in {1..180}; do
        movie=$(find data/rivive/videos -name 'rivive_*.mp4' -type f -print -quit 2>/dev/null || true)
        if test -n "$movie" && ffprobe -v error -show_entries stream=codec_name -of csv=p=0 "$movie" >codecs 2>/dev/null; then break; fi
        sleep .2
    done
    grep -Fx h264 codecs
    grep -Fx aac codecs
    ffprobe -v error -show_entries stream=codec_name,width,height,nb_frames -of csv=p=0 "$movie"
fi
press Escape
press Escape
press F1
console exit
wait "$game"
touch passed
GUI
if test "${RIVIVE_GAMESCOPE:-0}" = 1; then
    timeout -k 3s 90s gamescope --backend headless -W 1440 -H 900 -w 1440 -h 900 -r 120 -- bash window.sh "$binary"
else
    timeout -k 3s 90s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash window.sh "$binary"
fi
test -f passed
