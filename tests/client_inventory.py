"""List DDNet source areas missing a reference in the port's scenario table."""
import argparse
from collections import Counter, defaultdict
from fnmatch import fnmatchcase
from pathlib import Path

CLIENT = Path(__file__).resolve().parents[1]
SOURCE = CLIENT.parent / "ddnet/src"
PORT = CLIENT / "docs/PORT.md"
OUTPUT = CLIENT / "docs/CLIENT.md"
TREES = ("engine/client", "game/client", "game/editor", "engine/shared", "game/map", "game")


def scenarios():
    # Only the first table is the scenario registry. Later tables are test reports.
    table = PORT.read_text().split("| Сценарий | Ориентир в оригинале |", 1)[1]
    for line in table.split("\n\n", 1)[0].splitlines()[2:]:
        name, paths, status, evidence = [part.strip() for part in line.split("|")[1:-1]]
        if not evidence or status not in ("Часть", "Проверено", "Открыто"):
            raise ValueError(line)
        yield name, paths, status


def resolve(paths, files):
    parent = ""
    for item in paths.split(", "):
        if item.startswith(("components/", "prediction/")):
            item = "game/client/" + item
        if item.startswith(("engine/", "game/")):
            parent = item.rsplit("/", 1)[0]
        else:
            item = parent + "/" + item
        if (SOURCE / item).is_dir():
            item += "/*"
        matches = [f for f in files if fnmatchcase(f, item + ".cpp")]
        if not matches:
            raise ValueError(f"No original source for {item} in {paths}")
        yield from matches


def generate():
    files = {}
    for tree in TREES:
        pattern = "*.cpp" if tree == "game" else "**/*.cpp"
        for file in (SOURCE / tree).glob(pattern):
            files[file.relative_to(SOURCE).as_posix()] = tree
    if not files:
        raise ValueError(f"No DDNet code under {SOURCE}")
    registry = list(scenarios())
    by_file = defaultdict(list)
    for index, (_, paths, _) in enumerate(registry, 1):
        for file in set(resolve(paths, files)):
            by_file[file].append(str(index))
    states = Counter(status for _, _, status in registry)
    out = [
        "# Учёт сценариев и исходников DDNet 20.4", "",
        "Основа учёта — первая таблица [PORT.md](PORT.md). Группа получает статус «Проверено» только в пределах указанного сценария. "
        "При оценке готовности клиента нужны проверки всех функций, включая ещё не выделенные в отдельные сценарии. "
        "Ни количество файлов, ни количество групп не дают процента переноса.", "",
        f"Всего групп — {len(registry)}. Проверено {states['Проверено']}, частично перенесено {states['Часть']}, открыто {states['Открыто']}.",
        "", "## Что ещё нужно разобрать", "",
        "Ниже перечислены файлы без ориентира в реестре. Часть общих файлов может относиться только к серверу или другой платформе. "
        "Для каждого пропуска нужно определить применимость к клиенту, найти реализацию или добавить сценарий. "
        "Совпадение пути с шаблоном целого каталога, например редактора, означает только связь с группой.", "",
        "| Дерево исходников | Файлов .cpp | Без ссылки в реестре |",
        "| --- | ---: | ---: |",
    ]
    for tree in TREES:
        paths = [p for p, group in files.items() if group == tree]
        out.append(f"| `{tree}` | {len(paths)} | {sum(p not in by_file for p in paths)} |")
    out += ["", "В строке `game` учтены только файлы верхнего уровня. Заголовки, код платформ в `base`, генераторы и сторонние библиотеки в эту выборку не входят.",
            "", "## Реестр", "", "| № | Группа | Состояние |", "| ---: | --- | --- |"]
    for index, (name, _, status) in enumerate(registry, 1):
        out.append(f"| {index} | {name} | {status} |")
    for title, present in [("Файлы без привязки", False), ("Привязки к группам", True)]:
        out += ["", "## " + title, "", "| Оригинал | Номера групп |", "| --- | --- |"]
        for file in sorted(files):
            if (file in by_file) == present:
                numbers = ", ".join(by_file.get(file, [])) or "—"
                out.append(f"| [{file}](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/{file}) | {numbers} |")
    out += ["", "Обновление из `rust-client` командой `python3 tests/client_inventory.py`. Для сверки без записи добавьте `--check`.", ""]
    return "\n".join(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    contents = generate()
    if check:
        if OUTPUT.read_text() != contents:
            raise SystemExit("Outdated docs/CLIENT.md")
    else:
        OUTPUT.write_text(contents)
