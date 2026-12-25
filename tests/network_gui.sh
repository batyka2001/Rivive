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
read -r port primary secondary contact replacement < <(python3 - <<'PY'
import socket
peers=[socket.socket(type=socket.SOCK_DGRAM) for _ in range(5)]
for s in peers: s.bind(("127.0.0.1",0))
print(*(s.getsockname()[1] for s in peers))
PY
)
export port primary secondary contact replacement
python3 -c 'import secrets; print(secrets.token_hex(12))' >temporary-key
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_motd Welcome to Tutorial\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\nsv_rcon_password %s\n' "$port" "$(cat temporary-key)" > autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true;wait "$server" || true;rm -rf -- "$work"' EXIT
for attempt in {1..75}; do test ! -p test.fifo || break; sleep .1; done
test -p test.fifo
timeout -k 3s 85s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
endpoint="tw-0.7+udp://127.0.0.1:$port"
"$1" --info "$endpoint" --bindaddr 127.0.0.1 --port "$contact" | grep -F Tutorial
"$1" "$endpoint" --name Runner --no-http --no-cache --bindaddr 127.0.0.1 --port "$primary" >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..110}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win" && grep -Fq "'Runner' entered" server.log; then break; fi
    sleep .1
done
test -n "$win" && grep -Fq "'Runner' entered" server.log
xdotool windowfocus "$win"
sleep .8
press() { xdotool key "$1"; sleep .3; }
console() { xdotool type --delay 24 -- "$1"; press Return; }
printf '%s\n' 'broadcast Server bulletin' >test.fifo
sleep .5
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-welcome.png"; fi
press Escape
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-bulletin.png"; fi
press F1
console 'cl_motd_time 0; cl_print_motd 0; cl_print_broadcasts 0'
console 'cl_unpredicted_shadow 3; cl_unpredicted_shadow_alpha 45; cl_predict_dummy 0'
printf '%s\n' 'sv_motd Hidden greeting' 'broadcast Hidden bulletin' >test.fifo
sleep .4
console "cl_dummy_port $secondary; cl_contact_port $contact"
console dummy_connect
sleep 1.5
console "cl_port $replacement; net_reset"
console 'conn_timeout 45; conn_resend_requests_per_second 7'
console net_stats
# Type the random local-server password from stdin, never echo it in test logs.
printf 'rcon_auth %s' "$(cat temporary-key)" | xdotool type --delay 31 --file -
sleep .35
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-masked.png"; fi
press Return
sleep 1.5
console 'cl_dummy 1; rcon status'
sleep .9
console dump_remote_console
console dump_local_console
press F2
sleep .4
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
console logout
sleep .65
press F1
console 'cl_dummy 0; rcon logout'
sleep .5
console exit
wait "$game"
python3 - <<'CHECK'
from pathlib import Path
import os,json
root=Path("data/rivive/dumps")
local=next(root.glob("local_*.txt")).read_text()
remote=next(root.glob("remote_*.txt")).read_text()
settings=Path("cfg/rivive/settings.json").read_text()
assert Path("temporary-key").read_text().strip() not in local+remote+settings+Path('game.log').read_text()
assert 'rcon_auth' not in local
assert "UDP main {}    dummy {}".format(os.environ["primary"],os.environ["secondary"]) in local
assert "contact  127.0.0.1:"+os.environ['contact'] in local
assert any("[Dummy]" in line and "Runner" in line for line in remote.splitlines())
assert local.count("[motd] Welcome to Tutorial")==1
assert local.count("[broadcast] Server bulletin")==1
assert "Hidden greeting" not in local and "Hidden bulletin" not in local
assert "RESEND received" in local and "limit 7/s" in local
p=json.loads(settings)
assert p["cl_motd_time"]==0 and p["cl_print_motd"]==0 and p["cl_print_broadcasts"]==0
assert p["cl_unpredicted_shadow"]==3 and p["cl_unpredicted_shadow_alpha"]==45 and p["cl_predict_dummy"]==0
assert p["conn_timeout"]==45 and "conn_resend_requests_per_second" not in p
assert p.get("cl_port",0)==0 and "bindaddr" not in p
assert p["cl_dummy_port"]==int(os.environ["secondary"])
assert p["cl_contact_port"]==int(os.environ["contact"])
print("MOTD, broadcasts, prediction, RCON and port settings passed on Tutorial")
CHECK
GUI
