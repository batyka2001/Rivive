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
console() { xdotool type --delay 24 -- "$1"; press Return; }
snap() { if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-$1.png"; fi; }
start_game "$1" 1
press F1
console 'cl_confirm_disconnect_time 0; cl_confirm_quit_time 0'
console 'cl_chat_background_color 0xaa00ff20; cl_chat_teamcolors 1; cl_chat_old 0'
console 'say hello-rivive'
press F1
sleep .8
snap modern
press F1
console 'cl_chat_old 1'
press F1
snap classic
press Escape
press ctrl+d
snap disconnect
! grep -Fq "'Runner' has left" server.log || exit 1
press Escape
press ctrl+d
press Return
for attempt in {1..40}; do if grep -Fq "'Runner' has left" server.log; then break; fi; sleep .1; done
grep -F "'Runner' has left" server.log
press Escape
snap quit
press Escape
kill -0 "$game"
press Escape
press Return
wait "$game"
trap - EXIT
python3 - <<'CHECK'
import json,pathlib
p=json.loads(pathlib.Path("cfg/rivive/settings.json").read_text())
assert p['cl_chat_background_color']==0xaa00ff20
assert p['cl_chat_old']==1 and p['cl_chat_teamcolors']==1
assert p['cl_confirm_quit_time']==p['cl_confirm_disconnect_time']==0
assert 'cl_save_settings' not in p
CHECK
cp cfg/rivive/settings.json initial.json
start_game "$1" 2
press F1
console 'cl_save_settings 0; cl_chat_old 0; cl_confirm_quit_time -1; snd_volume 13'
console exit
wait "$game"
trap - EXIT
cmp initial.json cfg/rivive/settings.json
echo 'Chat, disconnect, quit and unchanged preferences passed'
GUI
