#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export DDNET_SERVER="$(realpath "${DDNET_SERVER:-../local-server/DDNet-Server}")"
test -x "$binary" && test -x "$DDNET_SERVER" || exit 1
mkdir -p "${2:-target/settings-gui}"
export artifacts="$(realpath "${2:-target/settings-gui}")" maps="$(realpath "$(dirname "$DDNET_SERVER")/data/maps")"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"

# Keep links and file-manager launches inside the test environment.
mkdir -p "$work/bin"
cat > "$work/bin/xdg-open" <<'STUB'
#!/usr/bin/env bash
printf '%s\n' "$1" >> "$HOME/opened"
STUB
chmod +x "$work/bin/xdg-open"
export PATH="$work/bin:$PATH"

# Start in a different display range from concurrent GUI suites. Older
# xvfb-run versions select the first free number before Xvfb locks it.
timeout -k 3s 175s xvfb-run -n 299 -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
binary=$1
# Keep a child server's temporary storage inside the isolated test profile.
TMPDIR="$HOME" "$binary" --maps "$maps" --name Runner >game.log 2>&1 &
game=$!
stop_test_clients() {
    if test -n "${guest:-}"; then kill "$guest" 2>/dev/null || true; fi
    # A failed GUI assertion can bypass the in-game disconnect command.
    while read -r child; do
        if test "$(readlink /proc/"$child"/exe)" = "$DDNET_SERVER"; then
            kill "$child" 2>/dev/null || true
        fi
    done < <(pgrep -P "$game" -x DDNet-Server || true)
    kill "$game" 2>/dev/null || true
}
trap stop_test_clients EXIT
for attempt in {1..100}; do
    win=$(xdotool search --onlyvisible --name 'Rivive - DDNet Rust' | head -1)
    if test -n "$win"; then break; fi
    sleep .1
done
test -n "$win" || { cat game.log; exit 1; }
xdotool windowfocus "$win"
sleep 1.1
xdotool key F8
sleep .4
snap() { sleep .45; timeout 3s import -window "$win" "$artifacts/$1.png"; }
click() { xdotool mousemove --window "$win" "$1" "$2" click 1; sleep .3; }
xdotool mousemove --window "$win" 670 252
snap menu
tab() { click 1062 $((80+$1*56)); }
click 639 503
snap language
tab 1; snap general
click 680 150
grep -q '/rivive/themes$' opened
click 547 150; click 547 150; snap notheme
click 547 150; snap autumn
click 469 693; click 651 693; click 832 693
test -s cfg/rivive/settings.json
test -s data/rivive/ddnet-saves.txt
tab 2; snap player
click 320 367
xdotool type --delay 90 -- 'Oasis'
sleep .3
xdotool key Return
snap clan
click 405 578
sleep .25
xdotool type --delay 90 -- '643'
sleep .4
xdotool key Return
snap ru
tab 3; snap tee
click 905 210; click 615 257; snap colors
click 811 147; snap skins
xdotool key Escape; sleep .42
tab 4; snap hud
click 296 148; snap chat
click 475 144; snap name
click 603 148; snap hook
click 809 147; snap laser
click 609 690; snap copied
click 817 689; snap reset
tab 5; snap controls
click 833 214; xdotool key 3 Return; snap precise
click 428 147; snap binds
xdotool key Escape; sleep .38
tab 6; snap graphics
# Use the window-size arrows and Apply in the 1024x720 menu coordinate system.
# Canvas::menu_layout centers the menu and scales it by height at both sizes.
size_click() {
    local height=$1 x=$2
    click "$((640 + (x - 512) * height / 720))" "$((516 * height / 720))"
}
size_click 800 287; size_click 800 694; snap resized
xdotool getwindowgeometry --shell "$win" | grep -q '^HEIGHT=720$'
size_click 720 583; size_click 720 694; snap restored
xdotool getwindowgeometry --shell "$win" | grep -q '^HEIGHT=800$'
tab 7; snap sound
click 897 300; snap levels
click 646 534; snap logscale
click 832 534; xdotool key 2 6 Return; snap quieter
tab 8; snap ddnet
tab 9; snap assets
click 321 150; click 362 335; snap game06
click 800 709
tab 10; snap credits
click 260 155
grep -q '/rivive/assets/game$' opened
grep -q '^https://ddnet.org/staff$' opened
xdotool key Escape; sleep .4
xdotool key F5; sleep .65
click 1050 583
xdotool mousemove --window "$win" 80 255; sleep .15
xdotool key Return; sleep 2.4
server=$(pgrep -P "$game" -x DDNet-Server|head -1)
test -n "$server"
dir=$(readlink /proc/"$server"/cwd)
snap playing
port=$(awk '$1=="sv_port" {print $2}' "$dir/autoexec_server.cfg")
"$binary" --headless "127.0.0.1:$port" --maps "$maps" --name 'Ice Runner' --clan 'Glacier' --country 804 >guest.log 2>&1 &
guest=$!
sleep 1.4
xdotool keydown Tab; snap scoreboard
xdotool key Alt_L; sleep .4
xdotool mousemove_relative -- -38 -49; snap pointer
xdotool click 3; snap popup
xdotool mousemove_relative -- 14 17; sleep .2; xdotool click 1; snap friend
xdotool mousemove_relative -- 24 0; sleep .2; xdotool click 1; snap blocked
xdotool mousemove_relative -- 0 14; sleep .25; xdotool click 1; snap spectate
xdotool key Escape; snap locked
xdotool keyup Tab; snap followed
xdotool keydown Tab; sleep .4; xdotool click 2; snap middle
xdotool keyup Tab; sleep .33
xdotool key q; sleep .7
kill "$guest" 2>/dev/null || true
wait "$guest" || true
guest=
head -3 guest.log
xdotool key Escape; snap pause
click 1051 727; snap ingame
tab 9; click 205 148; click 342 278; snap entityset
tab 2; snap gameplayer
tab 5; click 408 146; snap livebind
xdotool key Escape; snap liveback
tab 8; xdotool key Page_Down; snap layers
# On DDNet page 2 the overlay percentage follows the six prediction rows.
click 832 490; xdotool key 5 0 Return; snap half
tab 4; click 209 146; snap livehud
xdotool key Escape; snap back
xdotool key Escape; snap resume
xdotool key F5; snap artwork
xdotool key F5; snap entities
xdotool key Escape; sleep .4
xdotool key ctrl+d; sleep .8
test ! -d "$dir"
snap post
xdotool key Escape; sleep .45
if kill -0 "$game" 2>/dev/null; then xdotool key Escape; fi
wait "$game"
trap - EXIT
settings="$HOME/cfg/rivive/settings.json"
grep -E 'ui_settings_page|cl_asset|^  "clan"|^  "country"|snd_volume|player_use_custom_color|player_color_body|snd_gun|friends' "$settings"
python3 - "$settings" <<'CHECK'
import json, sys
with open(sys.argv[1]) as file:
    prefs = json.load(file)
for key, value in {
    "cl_asset_game": "game_06", "cl_assets_entities": "default",
    "clan": "Oasis", "country": 643, "player_use_custom_color": True,
    "snd_volume": 26, "snd_gun": 0, "ui_settings_page": 4,
    "cl_menu_map": "autumn", "cl_overlay_entities": 100,
    "sensitivity": 0.03, "window_size": [1280, 800],
    "cl_laser_sg_inner_color": 1467241,
}.items():
    assert prefs[key] == value, (key, prefs[key], value)
assert prefs["player_color_body"] != 65408
assert "Ice Runner" in str(prefs["friends"])
CHECK
grep -q 'Rivive Vulkan' game.log
tail -5 game.log
GUI
