#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
test -x "$binary" || exit 1
export fixture="$(realpath tests/fixtures/ddnet7_81a2cb137.demo)"
export maps="$(realpath tests/fixtures)"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
mkdir -p "$XDG_CONFIG_HOME/rivive"
printf '{"gfx_fsaa_samples":4}\n' >"$XDG_CONFIG_HOME/rivive/settings.json"

timeout -k 3s 85s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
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
xdotool windowsize "$win" 801 503
sleep .4
press F1
console 'cl_video_recorder_fps 24'
console 'cl_video_sound_enable 1'
console 'start_video test'
console 'demo_play'
sleep .8
console 'demo_pause'
console 'video_status'
console 'video_status'
console 'stop_video'
for i in {1..100}; do if test -s data/rivive/videos/test.mp4; then break; fi; sleep .1; done
console 'dump_local_console'
cat data/rivive/dumps/local_*.txt
test "$(grep 'test.mp4 .*FPS' data/rivive/dumps/local_*.txt | wc -l)" = 2
test "$(grep 'test.mp4 .*FPS' data/rivive/dumps/local_*.txt | sort -u | wc -l)" = 1
grep 'Vulkan MSAA' game.log
python3 - <<'PY'
import json,subprocess
path='data/rivive/videos/test.mp4'
s=json.loads(subprocess.check_output(['ffprobe','-loglevel','error','-show_streams','-of','json',path]))
v,a=s['streams']
print(v['codec_name'],v['nb_frames'],v['duration'],a['codec_name'],a['duration'])
assert int(v['nb_frames']) > 2 and v['r_frame_rate']=='24/1'
assert v['codec_name']=='h264' and a['codec_name']=='aac'
assert (v['width'],v['height'])==(802,504)
assert abs(float(v['duration'])-float(a['duration']))<0.03
PY
console quit
wait "$game"
GUI
