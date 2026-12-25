//! Audit names exposed in help and binds against literal DDNet registrations.
//! A name match is not a claim about semantics or feature completeness.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

type Inventory = BTreeMap<String, BTreeSet<String>>;

fn collect(
    dir: &Path,
    root: &Path,
    commands: &mut Inventory,
    settings: &mut Inventory,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(&path, root, commands, settings)?;
            continue;
        }
        if !entry.file_type()?.is_file()
            || !matches!(path.extension().and_then(|v| v.to_str()), Some("cpp" | "h"))
        {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        let file = path.strip_prefix(root)?.display().to_string();
        for (i, line) in source.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || !code.contains("CFGFLAG_CLIENT") {
                continue;
            }
            let origin = format!("{}#L{}", file, i + 1);
            if let Some((_, tail)) = code.split_once("Register(\"")
                && let Some((name, _)) = tail.split_once('"')
                && !name.is_empty()
            {
                commands.entry(name.into()).or_default().insert(origin);
            } else if code.starts_with("MACRO_CONFIG_")
                && let Some(name) = code.split(',').nth(1)
            {
                settings
                    .entry(name.trim().into())
                    .or_default()
                    .insert(origin);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "reads sibling DDNet tree, set RIVIVE_UPDATE_INTERFACES=1 to regenerate the inventory"]
fn original_console_inventory() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = dir.join("../ddnet/src");
    if !root.is_dir() {
        return Ok(());
    }
    let mut commands = Inventory::new();
    let mut settings = Inventory::new();
    for sub in [
        "engine/client",
        "engine/shared",
        "game/client",
        "game/editor",
    ] {
        collect(&root.join(sub), &root, &mut commands, &mut settings)?;
    }
    let console: BTreeSet<_> = console::COMMANDS
        .iter()
        .chain(settings::NAMES)
        .chain(settings::ASSETS)
        .chain(browser::NAMES)
        .chain(camera::NAMES)
        .chain(rivive::PredictionOptions::NAMES)
        .chain(hud::NAMES)
        .chain(hud::PLATES)
        .chain(hud::PACKED_COLORS)
        .chain(chat::NAMES)
        .chain(export::NAMES)
        .chain(reports::NAMES)
        .copied()
        .collect();
    let binds: BTreeSet<_> = binds::actions()
        .filter_map(|s| s.split_ascii_whitespace().next())
        .collect();
    let mut out = String::from(
        "# Сверка имён консольных команд и настроек\n\nИсходная ревизия DDNet `81a2cb137`. В таблицы входят однострочные регистрации `Register` с буквальным именем и макросы `MACRO_CONFIG_*` с флагом `CFGFLAG_CLIENT` в engine/client, engine/shared, game/client и game/editor. Условные блоки препроцессора не вычисляются. Динамические имена и многострочные регистрации могут отсутствовать.\n\nМетка F1 означает совпадение имени в подсказках локальной консоли. Метка bind означает совпадение первого слова действия в подсказках для привязок. Прочерк означает, что такого имени нет в этих подсказках. Это инвентаризация для поиска пробелов. Совпадение имени не проверяет аргументы, поведение, доступность через меню или совместимость файлов. Эти числа не входят в оценку процента переноса.\n\nДля обновления из каталога `rust-client` выполните `RIVIVE_UPDATE_INTERFACES=1 cargo test --locked --release --bin rivive original_console_inventory -- --ignored`. Без переменной тест сверяет документ с исходниками.\n",
    );
    for (heading, items) in [("Команды", commands), ("Настройки", settings)] {
        let status = |key: &str| match (console.contains(key), binds.contains(key)) {
            (true, true) => "F1, bind",
            (false, true) => "bind",
            (true, false) => "F1",
            _ => "—",
        };
        let matched = items.keys().filter(|key| status(key) != "—").count();
        writeln!(
            out,
            "\n## {heading}\n\nНайдено уникальных имён в оригинале — {}. Из них встречаются в подсказках Rivive — {matched}. Требуют сопоставления по поведению или переноса — {}.\n\n| Имя в DDNet | Подсказка Rivive | Регистрация в DDNet |\n| --- | --- | --- |",
            items.len(),
            items.len() - matched
        )?;
        for (key, origins) in items {
            let links = origins
                .iter()
                .map(|origin| {
                    let name = origin.rsplit('/').next().unwrap();
                    format!("[{name}](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/{origin})")
                })
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(out, "| `{key}` | {} | {links} |", status(&key))?;
        }
    }
    let path = dir.join("docs/INTERFACES.md");
    if std::env::var("RIVIVE_UPDATE_INTERFACES").as_deref() == Ok("1") {
        fs::write(&path, &out)?;
    }
    anyhow::ensure!(
        fs::read_to_string(path)? == out,
        "Update docs/INTERFACES.md with RIVIVE_UPDATE_INTERFACES=1"
    );
    Ok(())
}
