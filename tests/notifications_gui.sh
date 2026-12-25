#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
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
timeout -k 3s 60s dbus-run-session -- xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
# A private bus with our own notification daemon. No message can reach a
# session belonging to the user running the test.
python3 - <<'PYDBUS' &
import dbus, dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
from pathlib import Path
DBusGMainLoop(set_as_default=True)
name = 'org.freedesktop.Notifications'
class Sink(dbus.service.Object):
    @dbus.service.method(name, in_signature='susssasa{sv}i', out_signature='u')
    def Notify(self, app, replaces, icon, title, body, actions, hints, timeout):
        assert app == 'Rivive' and not actions
        assert hints['suppress-sound'] and hints['transient'] and timeout == 5000
        with open('notices', 'a') as f:
            print(title, body, file=f)
        return 1
bus = dbus.SessionBus()
owner = dbus.service.BusName(name, bus=bus)
sink = Sink(bus, '/org/freedesktop/Notifications')
Path('ready').touch()
GLib.MainLoop().run()
PYDBUS
sink=$!
for attempt in {1..80};do test ! -e ready || break;sleep .1;done
test -e ready
xmessage -name FocusSink -title FocusSink 'Private focus target' >/dev/null 2>&1 &
other=$!
"$1" "127.0.0.1:$port" --name Runner >game.log 2>&1 &
game=$!
trap 'kill "$game" "$other" "$sink" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
sleep .7
press() { xdotool key "$1"; sleep .22; }
console() { xdotool type --delay 22 -- "$1"; press Return; }
sleep 1.5
press F1

console 'cl_shownotifications 1'
press F1
background=$(xdotool search --onlyvisible --name '^FocusSink$' | head -1)
printf 'server_alert Focused\n' >test.fifo
sleep .55
xdotool windowfocus "$background"
sleep .6
test ! -e notices
printf 'server_alert Race <b>test</b> & friends\n' >test.fifo
for attempt in {1..40}; do test ! -s notices || break; sleep .1;done
grep -F 'Race &lt;b&gt;test&lt;/b&gt; &amp; friends' notices
printf 'mod_alert 0 From moderator\n' >test.fifo
for attempt in {1..40}; do grep -qF 'From moderator' notices && break;sleep .1;done
grep -F 'From moderator' notices
xdotool windowfocus "$win"
sleep .4
press F1
console 'cl_shownotifications 0'
press F1
xdotool windowfocus "$background"
sleep .35
printf 'server_alert Disabled\n' >test.fifo
sleep .65
test "$(wc -l <notices)" = 2
xdotool windowfocus "$win"
sleep .35
press F1
console dump_local_console
grep -hF '[server_alert] Disabled' data/rivive/dumps/local_*.txt
console exit
wait "$game"
GUI
