"""Compare DDNet extension declarations with literal UUIDs in the Rust client."""
import argparse
from pathlib import Path
import re
import uuid

ROOT = Path(__file__).resolve().parents[1]
DDNET = ROOT.parent / "ddnet"
REPORT = ROOT / "docs/PROTOCOL.md"
# TEEWORLDS_NAMESPACE from engine/shared/uuid_manager.cpp
NAMESPACE = uuid.UUID("e05ddaaa-c4e6-4cfb-b642-5d48e80c0029")
SOURCES = (
    ("Системные сообщения", "src/engine/shared/protocol_ex_msgs.h",
     r'^UUID\((\w+),\s*"([^"]+)"'),
    ("Игровые сообщения", "datasrc/network.py",
     r'^\s*NetMessageEx\("([^"]+)",\s*"([^"]+)"'),
    ("Объекты и события", "datasrc/network.py",
     r'^\s*Net(?:Object|Event)Ex\("([^"]+)",\s*"([^"]+)"'),
)


def inventory():
    literals = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for line, code in enumerate(path.read_text().splitlines(), 1):
            for value in re.findall(r'"([0-9a-fA-F-]{36}|[^"\s]+@[^"\s]+)"', code):
                literals.setdefault(value.lower(), (path.relative_to(ROOT), line))
    result = [
        "# Расширения протокола DDNet 20.4", "",
        "Таблицы сопоставляют объявления DDNet с первым строковым литералом имени "
        "или UUID в `src/**/*.rs`. UUID вычисляется по [правилам DDNet]"
        "(https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/uuid_manager.cpp). Совпадение может вести на "
        "тест или константу. Обработку пакета нужно проверять отдельно. Прочерк "
        "означает, что литерал не найден. Динамические имена и массивы байтов "
        "могут не попасть в поиск. Примеры MyOwn включены для полноты списка.", "",
        "Для обновления выполните `python3 tests/protocol_inventory.py` из каталога "
        "`rust-client`. Для проверки добавьте `--check`.", "",
    ]
    for title, source, pattern in SOURCES:
        rows = []
        found = 0
        for index, code in enumerate((DDNET / source).read_text().splitlines(), 1):
            match = re.match(pattern, code)
            if not match:
                continue
            name, key = match.groups()
            identifier = str(uuid.uuid3(NAMESPACE, key))
            location = literals.get(identifier) or literals.get(key.lower())
            rust = "—"
            if location:
                found += 1
                path, line = location
                rust = f"[`{path.name}#L{line}`](../{path}#L{line})"
            rows.append(f"| [`{name}`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/{source}#L{index}) | `{key}` | {rust} |")
        if not rows or not found:
            raise ValueError(f"Unable to match {source} against Rust source")
        result.extend([
            f"## {title}", "", f"Найдено совпадений по идентификатору — {found} из {len(rows)}.", "",
            "| Объявление DDNet | Имя расширения | Совпадение в Rust |",
            "| --- | --- | --- |", *rows, "",
        ])
    return "\n".join(result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    report = inventory()
    if args.check:
        if not REPORT.exists() or REPORT.read_text() != report:
            raise SystemExit("docs/PROTOCOL.md is stale")
    else:
        REPORT.write_text(report)
