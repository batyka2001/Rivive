#!/usr/bin/env bash
# End-to-end test of the shipped Vulkan executable. Every input event goes to
# a private virtual X display. Never reuse DISPLAY or the user's preferences.
set -euo pipefail
cd "$(dirname "$0")/.."
binary=$(realpath "${1:-./rivive}")
export root="$PWD"
export report="$PWD/docs/BINDINGS.md"
export mode="${2:---check}"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS SESSION_MANAGER
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data"
export XDG_CACHE_HOME="$work/cache" LC_ALL=C ALSA_CONFIG_PATH="$work/alsa.conf"
printf 'pcm.!default { type null }\n' >"$ALSA_CONFIG_PATH"
python3 - <<'PY'
import re,json,os,subprocess
from pathlib import Path
root=Path(os.environ['root'])
data=(root/'docs/INTERFACES.md').read_text().split('## Настройки')[1]
keys=set(re.findall(r'^\| `([a-z_0-9]+)` \| F1, bind ',data,re.M))
spec={}
header=root.parent/'ddnet/src/engine/shared/config_variables.h'
text=subprocess.check_output(["cpp","-P","-DCONF_FAMILY_UNIX=1",
    "-DMACRO_CONFIG_INT(a,b,c,d,e,...)=OPTION __LINE__ b c d e",str(header)],text=True)
for line in text.splitlines():
    if not line.startswith("OPTION "): continue
    _,index,key,*parts=line.split()
    if key not in keys: continue
    assert key not in spec and len(parts)==3,key
    spec[key]=[*map(int,parts),int(index)]
assert spec
Path('expect.json').write_text(json.dumps(spec))
folder=Path('cfg/rivive')
folder.mkdir(exist_ok=True,parents=True)
# Invalid assignments report the local interval without modifying the bind.
lines=[]
for i,key in enumerate(sorted(spec)):
    if i%60==0: lines.append("clear_local_console")
    lines.extend([f"reset {key}",f'bind h "+toggle {key} -2147483648 0"'])
    if i%60==59 or i+1==len(spec): lines.append("dump_local_console")
(folder/'probe.cfg').write_text('\n'.join(lines))
PY
# Start in a different display range from concurrent GUI suites. Older
# xvfb-run versions select the first free number before Xvfb locks it.
timeout -k 3s 60s xvfb-run -n 399 -a -s '-screen 0 1440x900x24 -noreset -nolisten tcp' bash -seu -- "$binary" <<'GUI'
"$1" --name Runner >game.log 2>&1 &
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
press F1
console 'exec probe.cfg'
sleep .5
python3 - <<'BOUNDS'
from pathlib import Path
import json,re
actual="\n".join(p.read_text() for p in Path("data/rivive/dumps").glob("local_*.txt"))
keys=sorted(json.loads(Path("expect.json").read_text()))
lines=[]
for i,key in enumerate(keys):
    m=re.search(rf' · {key} (-?\d+)\.\.(-?\d+)$',actual,re.M)
    assert m,key
    lo,hi=map(int,m.groups())
    if i%55==0: lines.append("clear_local_console")
    lines.extend([f'bind h "+toggle {key} {lo} {hi}"',
                  f'bind h "+toggle {key} {lo-1} {hi}"',
                  f'bind h "+toggle {key} {lo} {hi+1}"'])
    if i%55==54 or i+1==len(keys): lines.append("dump_local_console")
Path('cfg/rivive/limits.cfg').write_text('\n'.join(lines))
BOUNDS
console 'exec limits.cfg'
sleep .5
console exit
wait "$game"
GUI
python3 - <<'PY'
import os,json,re
from pathlib import Path
files=sorted(Path("data/rivive/dumps").glob("local_*.txt"))
actual="\n".join(p.read_text() for p in files)
spec=json.loads(Path('expect.json').read_text())
diff=[]
for key,(default,low,high,line) in sorted(spec.items()):
    value=re.search(rf'^{key} +(-?\d+)%?$',actual,re.M)
    limits=re.search(rf' · {key} (-?\d+)\.\.(-?\d+)$',actual,re.M)
    if not (value and limits):
        print(key,[v for v in actual.splitlines() if key in v][:4])
        raise SystemExit(1)
    got=tuple(map(int,[value[1],limits[1],limits[2]]))
    assert f'h  →  +toggle {key} {got[1]} {got[2]}' in actual,key
    assert actual.count(f' · {key} {got[1]}..{got[2]}\n')==3,key
    if (default,low,high)!=got: diff.append((key,line,(default,low,high),got))
def format_option(values):
    default,lo,hi=values
    return f'{default} ({lo}…{hi})'
rows=['# Проверка числовых настроек F1 и привязок','',
'Из [реестра имён](INTERFACES.md) выбраны настройки с поддержкой F1 и bind, объявленные через `MACRO_CONFIG_INT` в `engine/shared/config_variables.h` ревизии `81a2cb137` для Linux x86-64. Проверка запускает собранный клиент в Xvfb с пустым профилем. Значение берётся из ответа на `reset`, границы из сообщения о недопустимом числе в `+toggle`. Затем проверяется, что привязка принимает обе границы и отклоняет числа на единицу за каждой из них. В таблице приведены все расхождения. В скобках указан диапазон.','',
f'Проверено {len(spec)} настроек. У {len(spec)-len(diff)} совпадают и исходное значение, и обе границы. Расхождений — {len(diff)}. Это сравнение чисел, игровое поведение проверяется отдельно.','',
'| Настройка | DDNet | Rivive |','| --- | ---: | ---: |']
rows.extend(f'| [`{key}`](../../ddnet/src/engine/shared/config_variables.h#L{line}) | {format_option(ref)} | {format_option(got)} |' for key,line,ref,got in diff)
rows+=['','Запуск из `rust-client` — `bash tests/config_reference.sh ./rivive`. Для обновления после проверки расхождений добавьте `--update`. Необходимы Xvfb, xdotool, Python 3, cpp и Vulkan.','']
out='\n'.join(rows)
report=Path(os.environ['report'])
print(rows[4])
if os.environ['mode']=='--update':
    report.write_text(out)
elif report.read_text()!=out:
    print(out)
    raise SystemExit(1)
PY
