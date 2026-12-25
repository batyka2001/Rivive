# Сборка, архитектура, ограничения и проверки

Навигация: [README](../README.md) · [Оглавление документации](README.md) · [Реестр переноса](PORT.md)

## Сборка из исходников

Сборка проверена на Linux с Rust 1.98.1. Для графической версии нужны:
- Cargo и системный компоновщик;
- `pkg-config`;
- файлы разработки ALSA, `libudev` и `libdbus-1`;
- загрузчик Vulkan и совместимый драйвер (во время запуска).

Текстуры, шрифт, тема меню и звуки встраиваются в исполняемый файл. Каталог оригинального клиента DDNet для запуска не требуется.

### Обычная сборка

```sh
cargo build --release --locked
install -m755 target/release/rivive ./rivive
```

### Разовая сборка во временный `target`

Чтобы не накапливать артефакты сборки в каталоге проекта (следующая сборка в новом каталоге заново скомпилирует зависимости):

```sh
(
  set -eu
  build_dir=$(mktemp -d)
  export CARGO_TARGET_DIR="$build_dir/target" CARGO_INCREMENTAL=0
  trap 'cargo clean --target-dir "$CARGO_TARGET_DIR" && rmdir "$build_dir"' EXIT
  cargo build --release --locked
  install -m755 "$CARGO_TARGET_DIR/release/rivive" ./rivive.new
  mv -f ./rivive.new ./rivive
)
```

### Сборка без графики и звука (`--no-default-features`)

Обычная и headless-сборки поддерживают режимы `--headless` и `--frames N`:

```sh
cargo run --locked --no-default-features -- 127.0.0.1:8303 --frames 30
```

## Реализованные модули

| Модули (`src/`) | Возможности |
| --- | --- |
| `codec.rs`, `huffman.rs`, `transport.rs` | Упаковка чисел и строк, Хаффман, UDP, TKEN, подтверждения и повторная отправка |
| `seven/`, `wardrobe.rs`, `desktop/skin/seven.rs`, `desktop/draw/tee7.rs` | Протокол 0.7, составные скины 0.7, личные наборы JSON, редактор, предпросмотр и отрисовка |
| `client.rs`, `server_info.rs`, `download.rs` | Вход, смена карты, загрузка, ввод, чат, голосования, эмоции, зрители |
| `demo.rs`, `snapshot/demo.rs`, `client/demos.rs` | Запись, индекс кадров, дельты, воспроизведение, перемотка и монтаж демо |
| `ghost.rs`, `client/ghosts.rs`, `desktop/ghosts.rs` | Формат TWGHOST, автоматическая и ручная запись, показ призрака |
| `map/document.rs`, `desktop/editor.rs`, `desktop/local.rs` | Изменение карт и запуск локальной проверки |
| `snapshot.rs` | Сборка частей, контрольная сумма, дельты, история снимков, поиск расширенных объектов по UUID |
| `map.rs`, `desktop/scene.rs` | DATA v3/v4, игровые слои, тайлы, текстуры, четырёхугольники, параллакс, обрезка групп и анимация |
| `physics.rs`, `physics/` | Расчёт движения, прыжков, столкновений, полёта и тяги крюка, тайлов и траекторий снарядов |
| `desktop/` | Окно `winit`, захват мыши, рендер через `wgpu`/Vulkan, браузер серверов, консоль, привязки, настройки, скины, оружие, эффекты, индикаторы, таблица игроков, микшер звуков |

## Текущие ограничения

- **Предсказание**: горизонт ограничен 25 тиками. Поддерживаются `Sv_PreInput`, команды, соло, крюк по игрокам, заморозка, стопперы, ускорители, дополнительные прыжки, часть телепортов, зоны `tune` / `tune_zone`, состояния переключателей, двери `DDNetLaser`, пули, гранаты, молоток и дробовик (включая отскоки). При нескольких выходах телепорта выбор остаётся за сервером; взаимодействия нескольких игроков и порядок срабатывания тайлов могут отличаться от оригинала; в режимах `cl_antiping_players 2` и `3` контакты отслеживаются только в текущем окне предсказания. Возможны поправки сервера при телепортации снарядов, сериях рикошетов, новых выстрелах турелей и неизвестном вводе других игроков. Урон и подбор предметов подтверждает сервер.
- **Графика и шрифты**: отрисовка персонажей и эффекты упрощены; отдельное поле скоростей `CFlow` не перенесено. При ошибке чтения оформления доступен режим игровых тайлов. Без резервного шрифта часть иероглифов заменяется пустыми квадратами.
- **Редактор и локализация**: редактор пока не поддерживает декоративные слои, четырёхугольники, огибающие и размещение источников звука. Часть сообщений об ошибках остаётся на английском.
- **Прочее**: в работе остаются полная поддержка протокола 0.7, остальные расширения DDNet, полный монтаж демо, автообновление, интеграции Steam/Discord и другие платформы. Подробный список открытых задач — в [REMAINING.md](REMAINING.md).

## Проверки и тестирование

Для базовой проверки из чистой копии репозитория достаточно:

```sh
cargo test --release --locked
```

Тестовые данные (карта `Tutorial.map` 0.7 и подмножество шрифта для проверки растеризации) описаны в [tests/fixtures/README.md](../tests/fixtures/README.md).

### Проверка форматирования, линтеров, реестров и модульных тестов

Для проверки реестров и эталонов требуется соседнее дерево DDNet (`../ddnet`), `g++` (C++17 для браузера, C++20 для скинов):

```sh
cargo fmt --check
python3 tests/client_inventory.py --check
python3 tests/menu_inventory.py --check
python3 tests/protocol_inventory.py --check
python3 tests/world_inventory.py --check
python3 tests/browser_reference.py --check
python3 tests/skins_reference.py --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
```

Сверка имён консоли и настроек с деревом DDNet:

```sh
cargo test --locked --release --bin rivive original_console_inventory -- --ignored
```

(Добавьте `RIVIVE_UPDATE_INTERFACES=1` для обновления [INTERFACES.md](INTERFACES.md).)

### Сквозные тесты с локальным `DDNet-Server`

Сборка `DDNet-Server` и утилиты `demo_extract_chat` из соседнего дерева `../ddnet` (для тестов 0.7 сервер должен видеть каталог `data/maps7`):

```sh
cmake -S ../ddnet -B /tmp/rivive-server -G Ninja -DCLIENT=OFF -DTOOLS=OFF -DDOWNLOAD_GTEST=OFF -DCMAKE_BUILD_TYPE=Debug
cmake --build /tmp/rivive-server --target DDNet-Server -j 8

cmake -S ../ddnet -B /tmp/rv-demo-tools -G Ninja -DCLIENT=OFF -DSERVER=OFF -DTOOLS=ON -DDOWNLOAD_GTEST=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/rv-demo-tools --target demo_extract_chat -j 5
```

Запуск сетевых, протокольных и демо-тестов:

```sh
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --test server -- --ignored --nocapture
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --release --test sixup -- --ignored --nocapture
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --release --bin rivive desktop::dummy -- --include-ignored --nocapture
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --bin rivive console_on_original_server -- --ignored --nocapture
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --release --bin rivive desktop::network -- --include-ignored
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --release --test live_demo -- --ignored
DDNET_SERVER=/tmp/rivive-server/DDNet-Server DDNET_DEMO_EXTRACT_CHAT=/tmp/rv-demo-tools/demo_extract_chat cargo test --locked --release --test demo -- --ignored --nocapture
```

Дополнительные сетевые и Vulkan-тесты:

```sh
cargo test --locked --bin rivive render_original_maps -- --ignored --nocapture
cargo test --locked --bin rivive live_master -- --ignored --nocapture
cargo test --locked --lib live_map -- --ignored
DDNET_SERVER=/tmp/rivive-server/DDNet-Server cargo test --locked --release stalled_https_mirror_retries_udp_on_original_server -- --ignored
```

Для обратной проверки записей 0.7 укажите `DDNET_CLIENT` и `DDNET_SERVER` и выполните `python3 tests/demo7_reference.py`. Для проверки экспорта MP4 в тесте `demo` добавьте `DDNET_VIDEO_CHECK=1` (нужны `ffmpeg` и `ffprobe`).

### Оконные GUI-сценарии (`tests/*_gui.sh`)

Оконные сценарии запускают собранный `./rivive` в изолированном профиле под Xvfb (с драйвером Vulkan, `xdotool`; для части сценариев нужны ImageMagick, Pillow, FFmpeg/ffprobe, `cpp`, `dbus-run-session`, `DDNet-Server`).

| Скрипт | Что проверяет |
| --- | --- |
| `bash tests/friends_gui.sh ./rivive` | Ввод в главном меню и панель друзей |
| `bash tests/community_gui.sh ./rivive` | Вкладки сообществ, страны, команды F1 и сохранение настроек |
| `bash tests/library_gui.sh ./rivive` | Библиотека демо в отдельном профиле |
| `bash tests/video_recorder_gui.sh ./rivive` | Запись видео из плеера (нужны FFmpeg и ffprobe) |
| `bash tests/demo_gui.sh ./rivive` | Клипы, клавиши и перемотка на записи 0.7 |
| `bash tests/live_demo_gui.sh ./rivive` | Прямой просмотр растущей записи с локальным сервером |
| `DDNET_VIDEO_CHECK=1 bash tests/demo_controls_gui.sh ./rivive` | Управление плеером и экспорт видео |
| `bash tests/confirmation_gui.sh ./rivive` | Оба вида чата, подтверждение отключения/выхода и сохранность настроек |
| `RIVIVE_FAST_CONSOLE=1 bash tests/zoom_gui.sh ./rivive` | Пределы зума, сброс, привязка и быстрая последовательность команд F1 на сервере 0.7 |
| `bash tests/network_gui.sh ./rivive` | F1, RCON F2 и отсутствие пароля в дампах |
| `bash tests/config_gui.sh ./rivive` | Профили `.cfg`, перезапуск, зум и сброс управления Dummy на 0.7 |
| `bash tests/config_reference.sh ./rivive` | Сверка границ и начальных значений 182 числовых настроек с DDNet ([BINDINGS.md](BINDINGS.md)) |
| `bash tests/prediction_gui.sh ./rivive /tmp/rivive-prediction` | RTT, задержка UDP 88 мс в каждую сторону, кадры прыжка (для аппаратного прогона — `RIVIVE_TEST_GAMESCOPE=1`) |
| `DDNET_VIDEO_CHECK=1 bash tests/alert_gui.sh ./rivive` | Закрытие важных предупреждений и сравнение двух экспортов MP4 |
| `bash tests/notifications_gui.sh` | Уведомления D-Bus (`org.freedesktop.Notifications`) с локальным сервером |
| `bash tests/editor_gui.sh ./rivive` | Редактор (телепорт, ускоритель, undo/redo, открытие с диска) и тест по F5 |
| `bash tests/skins7_gui.sh ./rivive` | Сохранение наборов скинов 0.7, перезапуск и оба профиля |
| `DDNET_SERVER=/tmp/rivive-server/DDNet-Server bash tests/sixup_gui.sh ./rivive` | Протокол 0.7, скины 0.7 и запись демо (с `DDNET_VIDEO_CHECK=1` — также экспорт с внешней текстурой) |
