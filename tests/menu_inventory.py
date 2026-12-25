#!/usr/bin/env python3
"""Regenerate the menu review checklist from the supplied source trees."""
import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT.parent / "ddnet/src"
COMPONENTS = SOURCE / "game/client/components"
DESKTOP = ROOT / "src/desktop"
REPORT = ROOT / "docs/MENUS.md"
CONTROL = re.compile(
    r"(?<!::)\b(Do(?:Button(?:_\w+|Logic)|BackButton|ClearableEditBox|DropDown|"
    r"EditBox(?:_Search)?|KeyReader|Line_(?:ColorPicker|RadioMenu)|Scrollbar(?:H|Option)))\("
)
CONFIG = re.compile(r"^MACRO_CONFIG_(?:INT|STR|COL)\((\w+),\s*(\w+),", re.M)
IN_USE = re.compile(r"\bg_Config\.m_(\w+)")
LABEL = re.compile(r'Localize\("([^"]+)"')


def panel_names():
    rows = (DESKTOP / "settings/rows.rs").read_text().split("#[cfg(test)]")[0]
    hud = (DESKTOP / "hud.rs").read_text()
    packs = (DESKTOP / "settings/packs.rs").read_text().split("const DIRS")[0]
    keys = set(re.findall(r'\b([a-z][a-z_0-9]+),\s*"', rows))
    keys.update(re.findall(r'^\s+(cl_\w+),\d+,', hud, re.M))
    keys.update(re.findall(r'"((?:player|dummy)_\w+)"', rows))
    keys.update(re.findall(r'"(cl_asset\w+)"', packs))
    # Profile text edits, country and skin pickers, monitor selector and sidebar.
    keys.update("player_name player_clan player_country player_skin dummy_name dummy_clan "
                "dummy_country dummy_skin cl_run_on_join ui_settings_page gfx_screen cl_menu_map".split())
    return keys


def references(source, variables):
    fields = set()
    widgets = []
    for line_no, line in enumerate(source.read_text().splitlines(), 1):
        if line.lstrip().startswith(("//", "*", "/*")):
            continue
        raw = IN_USE.findall(line)
        names = sorted({variables.get(v, "m_" + v) for v in raw})
        fields.update(names)
        for match in CONTROL.finditer(line):
            found = LABEL.search(line, match.start())
            label = found.group(1).replace("|", "&#124;") if found else "—"
            widgets.append((line_no, match.group(1), label, names))
    return fields, widgets


def listing(names):
    return ", ".join(f"`{key}`" for key in sorted(names)) or "—"


def generate():
    variables = dict(CONFIG.findall((SOURCE / "engine/shared/config_variables.h").read_text()))
    known = panel_names()
    sources = sorted(COMPONENTS.glob("menus*.cpp")) + [COMPONENTS / "scoreboard.cpp"]
    assert len(sources) >= 20 and len(variables) > 200
    output = [
        "# Сверка меню с DDNet 20.4", "",
        "Список для ручной проверки по ревизии `81a2cb137`. Обновление из каталога "
        "`rust-client` командой `python3 tests/menu_inventory.py`. Для проверки добавьте `--check`.", "",
        "В таблице учтены обращения к `g_Config` и вызовы функций элементов интерфейса в исходниках. "
        "Сопоставление ищет имена в [строках настроек](../src/desktop/settings/rows.rs), "
        "[HUD](../src/desktop/hud.rs), [наборах ресурсов](../src/desktop/settings/packs.rs) "
        "и учитывает отдельно перечисленные поля профиля и выбор экрана. "
        "Совпадение может относиться к другой вкладке. Прочие имена могут быть доступны в F1 "
        "или отдельных окнах. Поведение проверяется отдельно в [журнале переноса](PORT.md).", "",
        "Один вызов может создавать целую группу кнопок. Условные ветки включены вместе. "
        "Динамические подписи, многострочные выражения и вспомогательные функции требуют ручной проверки. "
        "Знак «—» в столбце подписи означает, что на строке вызова нет буквальной строки Localize. "
        "Количество вызовов и совпадений не служит процентом готовности.", "",
        "| Компонент | Вызовы | Имена с совпадением | Прочие имена |", "| --- | ---: | ---: | ---: |",
    ]
    sections = []
    for source in sources:
        fields, controls = references(source, variables)
        matches = fields & known
        rest = fields - known
        url = "https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/" + source.name
        output.append(f"| [{source.stem}](#{source.stem}) | {len(controls)} | {len(matches)} | {len(rest)} |")
        sections.extend(["", f"## {source.stem}", "", f"[Исходник]({url})", "",
                         "**Имена с совпадением**", "", listing(matches), "",
                         "**Прочие имена**", "", listing(rest)])
        if controls:
            sections.extend(["", "| Строка | Элемент | Подпись | Имена в строке |", "| ---: | --- | --- | --- |"])
        for n, kind, label, keys in controls:
            sections.append(f"| [{n}]({url}#L{n}) | `{kind}` | {label} | {listing(keys)} |")
    return "\n".join(output + sections) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    rendered = generate()
    if args.check:
        if REPORT.read_text() != rendered:
            raise SystemExit("docs/MENUS.md is stale")
    else:
        REPORT.write_text(rendered)
