#!/usr/bin/env bash
# Inject a fixed 88 ms each way between one local client and a private DDNet
# server. Keep optional screenshots outside the disposable profile.
# Set RIVIVE_TEST_FPS to compare input deadlines under different FPS caps.
# RIVIVE_TEST_SIXUP=1 exercises the same relay with native 0.7 packets.
# RIVIVE_TEST_MAX_LATE optionally bounds late inputs per 100 on a stable GPU.
set -euo pipefail
if [[ -n ${RIVIVE_TEST_FPS:-} ]]; then
    [[ $RIVIVE_TEST_FPS =~ ^(0|[1-9][0-9]{0,3}|10000)$ ]] || exit 2
    export RIVIVE_TEST_FPS
fi
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
artifacts=$(realpath -m "${2:-$work}")
export artifacts
mkdir -p "$artifacts"
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
port=$(python3 -c 'import socket;s=socket.socket(type=socket.SOCK_DGRAM);s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
printf 'add_path $CURRENTDIR\nadd_path $DATADIR\n' >storage.cfg
printf 'sv_register 0\nbindaddr 127.0.0.1\nsv_sixup 1\nsv_map Tutorial\nsv_input_fifo test.fifo\nsv_port %s\n' "$port" >autoexec_server.cfg
"$DDNET_SERVER" >server.log 2>&1 &
server=$!
python3 - "$port" <<'PY' &
import time, socket, select, sys, collections, pathlib
s=socket.socket(type=socket.SOCK_DGRAM)
s.bind(('127.0.0.1',0))
pathlib.Path("external").write_text(str(s.getsockname()[1]))
server=('127.0.0.1',int(sys.argv[1]))
client=None
q=collections.deque()
while True:
    while q and q[0][0]<=time.monotonic():
        _,data,to=q.popleft()
        s.sendto(data,to)
    delay=max(0,q[0][0]-time.monotonic()) if q else 0.1
    if select.select([s],[],[],delay)[0]:
        data,addr=s.recvfrom(2048)
        if client is None and addr!=server:client=addr
        if addr in (server,client):
            q.append((time.monotonic()+.088,data,server if addr==client else client))
PY
relay=$!
trap 'kill "$relay" "$server" 2>/dev/null || true; wait "$relay" "$server" || true; rm -rf -- "$work"' EXIT
for t in {1..80}; do if test -f external && test -p test.fifo;then break;fi;sleep .1;done
cat >test-window.sh <<'GUI'
set -eu
unset WAYLAND_DISPLAY WAYLAND_SOCKET
# X11 window copies are blank with direct presentation. Ask the game
# for a screenshot on the GPU path, with no earlier notification on it.
take_frame() {
    if test "${RIVIVE_TEST_GAMESCOPE:-0}" = 1; then
        if test "$1" = shadow-jump; then xdotool key Print; fi
    else
        import -window "$win" "$artifacts/$1.png"
    fi
}
endpoint="127.0.0.1:$(cat external)"
if test "${RIVIVE_TEST_SIXUP:-0}" = 1; then endpoint="tw-0.7+udp://$endpoint"; fi
"$1" "$endpoint" --name Runner --no-http --no-cache --maps "$(dirname "$DDNET_SERVER")/data/maps" >game.log 2>&1 &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for attempt in {1..155};do
    if ! kill -0 "$game" 2>/dev/null;then tail -8 game.log;exit 1;fi
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win" && grep -Fq "'Runner' entered" server.log;then break;fi
    sleep .1
done
test -n "$win" && grep -Fq "'Runner' entered" server.log
xdotool windowfocus "$win"
sleep .7
xdotool key F1
sleep .5
xdotool type --delay 22 -- "${RIVIVE_TEST_FPS:+gfx_refresh_rate $RIVIVE_TEST_FPS; }cl_unpredicted_shadow 1; cl_unpredicted_shadow_alpha 65; cl_showpred 1; cl_showfps 1; cl_show_local_time_always 1; cl_old_gun_position 1"
xdotool key Return
sleep .4
xdotool key F1
sleep .6
xdotool keydown d
sleep .38
take_frame shadow
xdotool keydown space
sleep .23
take_frame shadow-jump
xdotool keyup space keyup d
sleep .5
xdotool keydown Tab
sleep .5
take_frame shadow-board
xdotool keyup Tab
xdotool key F1
sleep .4
xdotool type 'status; net_stats'
xdotool key Return
sleep .3
xdotool type 'dump_local_console'
xdotool key Return
sleep .5
xdotool type 'exit'
xdotool key Return
wait "$game"
grep -m1 "Rivive Vulkan" game.log
if test "${RIVIVE_TEST_GAMESCOPE:-0}" = 1;then
    cp data/rivive/screenshots/*.png "$artifacts/shadow-jump.png"
fi
python3 - <<'CHECK'
from pathlib import Path
import re,json,os
stats=next(Path("data/rivive/dumps").glob("local_*.txt")).read_text()
rtt=float(re.search(r"Server RTT +([0-9.]+) ms",stats)[1])
snapshots=int(re.search(r"Snapshots (\d+)",stats)[1])
assert rtt>=170 and snapshots>25,(rtt,snapshots)
if os.environ.get('RIVIVE_TEST_SIXUP') == '1':
    assert re.search(r"Online +tw-0[.]7",stats),stats[-700:]
if 'RIVIVE_TEST_MAX_LATE' in os.environ:
    late,samples=map(int,re.search(r"Input timing +late (\d+)/(\d+)",stats).groups())
    assert samples==100 and late<=int(os.environ['RIVIVE_TEST_MAX_LATE']),(late,samples)
assert 'pending 0    invalid 0' in stats,stats[-500:]
profile=json.loads(Path('cfg/rivive/settings.json').read_text())
if os.environ.get('RIVIVE_TEST_FPS'):
    cap=int(os.environ['RIVIVE_TEST_FPS'])
    assert profile.get('gfx_refresh_rate',0)==cap,profile.get('gfx_refresh_rate')
    print(f'gfx_refresh_rate {cap}')
for key,expected in [('cl_unpredicted_shadow',1),('cl_unpredicted_shadow_alpha',65),('cl_show_local_time_always',1),('cl_old_gun_position',1)]:
    assert profile[key]==expected,(key,profile.get(key))
print(stats[stats.rindex('Server RTT'):].strip())
Path("passed").touch()
CHECK
GUI

if test "${RIVIVE_TEST_GAMESCOPE:-0}" = 1;then
    ulimit -c 0
    timeout -k 4s 65s gamescope --backend headless -W 1440 -H 900 -w 1440 -h 900 -r 500 -- bash test-window.sh "$binary"
else
    timeout -k 3s 65s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash test-window.sh "$binary"
fi
test -f passed
