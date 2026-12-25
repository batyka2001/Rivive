# Документация Rivive

Навигация: [README](../README.md)

Каталог `docs/` разделён на пользовательские руководства (`guide/`), скриншоты (`images/`), руководство разработчика и материалы сверки с оригинальным DDNet 20.4 (ревизия `81a2cb137`).

## Руководства пользователя (`docs/guide/`)

- [BROWSER.md](guide/BROWSER.md) — прямое подключение, список серверов, протокол 0.6/0.7, сообщества, фильтры, финиши, избранное, друзья, LAN и пинг.
- [CONTROLS.md](guide/CONTROLS.md) — захват мыши, раскладка клавиш, панель управления (`Ctrl+F1`), геймпад в Linux, сенсорное управление.
- [INTERFACE.md](guide/INTERFACE.md) — 11 разделов настроек, темы фона меню, пути XDG, игровое меню, HUD, подписи игроков, линия хука, чат, таблица игроков, статистика, скриншоты, голосования, уведомления D-Bus.
- [GAMEPLAY.md](guide/GAMEPLAY.md) — режимы Teeworlds 0.7 (DM/TDM/CTF/LMS/LTS, готовность, `whisper`), масштаб, динамическая камера, зритель, Multiview, физика, Telegun, псевдофлай, AntiPing и графики диагностики.
- [DUMMY.md](guide/DUMMY.md) — подключение, переключение, удержание действий, копирование, автоматический молоток и раздельное управление двумя персонажами.
- [SKINS-AND-PROFILE.md](guide/SKINS-AND-PROFILE.md) — профиль игрока, флаги стран, скины 0.6 (локальные и сетевые), составные скины 0.7 (наборы JSON, редактор и текстуры).
- [DEMOS-AND-GHOSTS.md](guide/DEMOS-AND-GHOSTS.md) — библиотека и плеер демо, прямой просмотр, нарезка клипов, конвертация 0.7 → 0.6, автозапись, повторы `F12`, экспорт видео MP4, призраки заездов.
- [EDITOR-AND-LOCAL.md](guide/EDITOR-AND-LOCAL.md) — редактор игровых слоёв (`F4`), автосохранение, тестирование по `F5`, локальная игра, Frost Sprint, Portal Run и телепорт к прицелу.
- [AUDIO-AND-GRAPHICS.md](guide/AUDIO-AND-GRAPHICS.md) — режимы окна, Vulkan, видеокарты, сглаживание, фон карты, резервные шрифты, звук, стереопанорама и звуковые слои карт.
- [CONSOLE-AND-NETWORK.md](guide/CONSOLE-AND-NETWORK.md) — локальная консоль (`F1`), привязки (`bind`, `toggle`, `+toggle`), файлы `.cfg`, RCON (`F2`), переподключение (`/timeout`), порты, загрузка и кэширование карт.

## Разработка и тестирование

- [DEVELOPMENT.md](DEVELOPMENT.md) — зависимости, сборка (включая headless), архитектура модулей `src/`, ограничения и запуск всех тестов.
- [tests/fixtures/README.md](../tests/fixtures/README.md) — происхождение и лицензии тестовых данных.

## Сверка с DDNet 20.4

### Ручные отчёты

- [PORT.md](PORT.md) — реестр групп сценариев переноса, сверка физики по тикам и команды воспроизведения проверок.
- [PORT-LOG.md](PORT-LOG.md) — хронологический журнал проверок выпусков `0.9.0–0.10.50`.
- [REMAINING.md](REMAINING.md) — оставшиеся задачи, приоритеты и ограничения.
- [BROWSER.md](BROWSER.md) — эталонная сверка сортировки, оценки задержки и подсчёта игроков в браузере серверов.

### Автоматически проверяемые реестры

Эти файлы генерируются и сверяются тестовыми скриптами — не редактируйте их вручную:

| Документ | Назначение | Команда проверки / обновления |
| --- | --- | --- |
| [CLIENT.md](CLIENT.md) | Учёт исходников `.cpp` DDNet по первой таблице `PORT.md` | `python3 tests/client_inventory.py [--check]` |
| [INTERFACES.md](INTERFACES.md) | Сверка имён команд F1 и настроек с `CFGFLAG_CLIENT` | `[RIVIVE_UPDATE_INTERFACES=1] cargo test --locked --release --bin rivive original_console_inventory -- --ignored` |
| [BINDINGS.md](BINDINGS.md) | Сверка начальных значений и границ 182 числовых настроек | `bash tests/config_reference.sh ./rivive [--update]` |
| [MENUS.md](MENUS.md) | Сверка элементов меню и обращений к `g_Config` | `python3 tests/menu_inventory.py [--check]` |
| [PROTOCOL.md](PROTOCOL.md) | Сверка UUID расширений протокола DDNet | `python3 tests/protocol_inventory.py [--check]` |
| [WORLD.md](WORLD.md) | Сверка предметов, частиц, эффектов и звуков карты | `python3 tests/world_inventory.py [--check]` |
