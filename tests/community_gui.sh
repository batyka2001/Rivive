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

timeout -k 3s 60s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" --name RiviveTest >game.log 2>&1 &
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
press F2
press ctrl+g
for attempt in {1..100}; do
    if test -s cache/rivive/ddnet-info.json; then break; fi
    sleep .2
done
test -s cache/rivive/ddnet-info.json
# Wait for the digest-checked official DDNet icon, independent of worker order.
digest=$(python3 -c 'import json; print(next(c["icon"]["sha256"] for c in json.load(open("cache/rivive/ddnet-info.json"))["communities"] if c["id"]=="ddnet"))')
for attempt in {1..75}; do
    if test -s "cache/rivive/communityicons/$digest.png"; then break; fi
    sleep .2
done
test -s "cache/rivive/communityicons/$digest.png"
sleep 2
xdotool mousemove --window "$win" 55 30
if test -n "${capture:-}"; then import -window "$win" "$capture"; fi
click 453 145
click 699 242
sleep .4
press Return
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-servers.png"; fi
# Opt in only for the synthetic player, then check the saved toggle.
press Tab
click 175 585
sleep 2
click 175 627
if test -n "${capture:-}"; then import -window "$win" "${capture%.png}-filters.png"; fi
press Escape
press F1
console 'add_favorite_community kog'
console 'add_excluded_type kog "Test Server"'
console 'add_excluded_community none'
console 'add_excluded_country all RUS'
console 'br_location as:cn'
console 'br_sort 5'
console 'br_sort_order 0'
console begin_favorite_group
console 'add_favorite 127.0.0.1:8321'
console 'add_favorite 127.0.0.1:8322'
console end_favorite_group
console quit
wait "$game"
python3 - <<'PY'
import json
data = json.load(open('cfg/rivive/settings.json'))
assert (data['br_location'], data['br_sort'], data['br_sort_order'])==('as:cn',5,0)
assert data['br_indicate_finished']==1 and data['br_filter_unfinished_map']==1
assert 'RiviveTest' not in open('cache/rivive/ddnet-info.json').read()
prefs = data['browser_groups']
assert data['favorites'][0]['addresses']==['127.0.0.1:8321','127.0.0.1:8322']
print(prefs)
assert prefs['favorites']==['ddnet','kog']
assert prefs['types']['kog']==['Test Server']
assert prefs['hidden']==['none']
assert prefs['countries']['all']==['RUS']
assert len(prefs['countries']['ddnet'])==1
PY
GUI
