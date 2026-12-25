#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
export parts_root="$PWD/assets/skins7"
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

timeout -k 3s 90s xvfb-run -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
start() {
"$@" >game.log 2>&1 &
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
console() { xdotool type --delay 22 -- "$1"; press Return; }
}
click() { xdotool mousemove --window "$win" "$((71+$1*10/9))" "$(($2*10/9))" click 1; sleep .28; }
start "$1"
press F6
press F4
sleep .7
import -window "$win" presets.png
click 722 456
press Tab
click 783 271
click 413 232
click 633 537
sleep .4
import -window "$win" parts.png
press ctrl+s
xdotool type --delay 48 -- fox
press Return
test ! -e data/rivive/skins7/fox.json
xdotool type --delay 48 -- MyFox
press Return
test -s data/rivive/skins7/MyFox.json
# The new set is filtered and selected. Applying it also closes the picker.
press Return
press F6
press F4
press F7
click 574 232
press Return
press F1
console exit
wait "$game"
cat cfg/rivive/settings.json > first.json
start "$1"
press F1
console 'player7_skin_body'
console 'player7_skin'
console 'player7_skin bluekitty'
console 'player7_skin MyFox'
console 'player7_skin_body'
console 'dummy7_skin_body'
console 'player7_skin_decoration'
console dump_local_console
cat data/rivive/dumps/local_*.txt > log.txt
grep -F 'player7_skin  MyFox' log.txt
test "$(grep -Fc 'player7_skin_body  fox' log.txt)" -ge 2
grep -F 'dummy7_skin_body  kitty' log.txt
grep -F 'player7_skin_decoration  hair' log.txt
press F1
press F6
press F4
xdotool type --delay 40 -- myfox
sleep .4
click 430 224
import -window "$win" filtered.png
press Delete
press Escape
test -s data/rivive/skins7/MyFox.json
press Delete
press Return
test ! -e data/rivive/skins7/MyFox.json
press Escape
press F1
console exit
wait "$game"
if test -n "${capture:-}"; then cp filtered.png "${capture%.png}-filtered.png"; cp parts.png "$capture"; cp presets.png "${capture%.png}-presets.png"; fi
python3 - <<'PYTEST'
import json
data=json.load(open('first.json'))
assert data['player7']['skin']['body']['filename']=='fox'
assert data['player7']['skin']['decoration']['filename']=='hair'
assert 90<=data['player7']['skin']['marking']['alp']<=98
assert data['dummy7']['skin']['body']['filename']=='kitty'
for key in ('player7','dummy7'):
    assert data[key]==json.load(open('cfg/rivive/settings.json'))[key]
PYTEST
# Load the same six images under new local names, then verify fallback and
# reload against the actual window. Crop out the animated menu and the labels.
python3 - <<'BUILD'
import json, os, pathlib, shutil
src=pathlib.Path(os.environ['parts_root'])
dst=pathlib.Path('data/rivive/skins7')
cfg=json.loads((src/'bluekitty.json').read_text())
cfg['skin']['decoration']={'filename':'hair','custom_colors':False}
(dst/'Baseline.json').write_text(json.dumps(cfg))
for key,part in cfg['skin'].items():
    (dst/key).mkdir(exist_ok=True)
    shutil.copyfile(src/key/(part['filename']+'.png'),dst/key/'localpart.png')
    part['filename']='localpart'
(dst/'Imported.json').write_text(json.dumps(cfg))
BUILD
start "$1" --skin7 Baseline
preview() {
    press F6
    press F4
    xdotool mousemove --window "$win" 771 341
    sleep .5
    import -window "$win" "$1.png"
    magick "$1.png" -crop 238x214+189+214 +repage -depth 8 rgb:"$1.rgb"
    press Escape
}
preview baseline
press F1
console 'player7_skin Imported'
console 'player7_skin_body'
console dump_local_console
grep -F 'player7_skin_body  localpart' data/rivive/dumps/local_*.txt
press F1
preview imported
mv data/rivive/skins7/body/localpart.png hidden.png
press F1
console refresh_skins
press F1
preview missing
mv hidden.png data/rivive/skins7/body/localpart.png
press F1
console refresh_skins
press F1
preview restored
press F1
console exit
wait "$game"
python3 - <<'COMPARE'
from pathlib import Path
base=Path("baseline.rgb").read_bytes()
assert len(base)==238*214*3
for name in ["imported","missing","restored"]:
    image=Path(name+".rgb").read_bytes()
    assert len(image)==len(base)
    difference=sum(abs(x-y) for x,y in zip(base,image))/len(base)
    print(name, "mean absolute channel difference", round(difference,4))
    assert (difference>4 if name=="missing" else difference<1)
COMPARE
GUI
