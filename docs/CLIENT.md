# Учёт сценариев и исходников DDNet 20.4

Основа учёта — первая таблица [PORT.md](PORT.md). Группа получает статус «Проверено» только в пределах указанного сценария. При оценке готовности клиента нужны проверки всех функций, включая ещё не выделенные в отдельные сценарии. Ни количество файлов, ни количество групп не дают процента переноса.

Всего групп — 56. Проверено 8, частично перенесено 47, открыто 1.

## Что ещё нужно разобрать

Ниже перечислены файлы без ориентира в реестре. Часть общих файлов может относиться только к серверу или другой платформе. Для каждого пропуска нужно определить применимость к клиенту, найти реализацию или добавить сценарий. Совпадение пути с шаблоном целого каталога, например редактора, означает только связь с группой.

| Дерево исходников | Файлов .cpp | Без ссылки в реестре |
| --- | ---: | ---: |
| `engine/client` | 41 | 6 |
| `game/client` | 90 | 4 |
| `game/editor` | 44 | 0 |
| `engine/shared` | 46 | 31 |
| `game/map` | 5 | 0 |
| `game` | 9 | 4 |

В строке `game` учтены только файлы верхнего уровня. Заголовки, код платформ в `base`, генераторы и сторонние библиотеки в эту выборку не входят.

## Реестр

| № | Группа | Состояние |
| ---: | --- | --- |
| 1 | Целые числа, строки, сжатие пакетов 0.6 | Проверено |
| 2 | Соединение 0.6, TKEN, потеря пакета в обе стороны, повторная отправка | Проверено |
| 3 | Переговоры версии и возможностей, расширения по UUID | Часть |
| 4 | Сборка частей снимка, дельты и CRC | Проверено |
| 5 | Время клиента, сглаживание, регулировка опережения | Часть |
| 6 | Загрузка карт по UDP, проверка SHA-256, локальный кеш и повторный вход | Проверено |
| 7 | HTTP-загрузка карт и резервный путь | Часть |
| 8 | Протокол 0.7, трансляция сообщений, объектов и запросов | Часть |
| 9 | RCON, команды сервера, права и автодополнение | Часть |
| 10 | Повторное подключение при потере связи, таймаут-коды | Часть |
| 11 | Второй сокет, смена управления, удержание крюка, копирование и молот | Часть |
| 12 | Главное и внутриигровое меню | Часть |
| 13 | Публичный список серверов, поиск и прямое подключение | Часть |
| 14 | Флаги и выбор страны | Часть |
| 15 | Персональные ограничения чата и эмоций | Часть |
| 16 | Избранное, друзья, сообщества, история | Часть |
| 17 | Чтение DATA v3/v4, распаковка и границы слоёв | Проверено |
| 18 | Тайлы, группы, параллакс, обрезка, текстуры, четырёхугольники | Часть |
| 19 | Кривые анимации, в том числе Безье | Часть |
| 20 | Ходьба, инерция, прыжки, столкновения и упругость | Часть |
| 21 | Полёт и тяга крюка, игроки, команды, соло и ограничения | Часть |
| 22 | Настройки предсказания и задержка отображения | Часть |
| 23 | Заморозка, разморозка, пополнение прыжков, джетпак | Часть |
| 24 | Стопперы, ускорители и телепорты | Часть |
| 25 | Состояния переключателей, двери, зоны настройки | Часть |
| 26 | Лазеры, оружие, снаряды, взрывы и подбор предметов | Часть |
| 27 | Притягиватели, плазма и другие объекты мира | Часть |
| 28 | Окно Linux, захват и отпускание мыши, фокус | Проверено |
| 29 | Вывод через Vulkan | Проверено |
| 30 | Горячие клавиши и консольные привязки | Часть |
| 31 | Управление с контроллера и сенсорного экрана | Часть |
| 32 | Камера, масштаб, наблюдение и свободный обзор | Часть |
| 33 | Имена, скины и анимация персонажей | Часть |
| 34 | Скины 0.7 | Часть |
| 35 | Чат, командные сообщения и локальная история | Часть |
| 36 | События, уведомления, эмоции, MOTD и объявления | Часть |
| 37 | Голосования и список вариантов | Часть |
| 38 | Время заезда, рекорды, заморозка и таблица игроков | Часть |
| 39 | Видимость HUD и фильтры чата | Часть |
| 40 | Статистика, отладочные графики и сетевые показатели | Часть |
| 41 | Частицы и графические эффекты | Часть |
| 42 | Звук событий, панорама и громкость | Часть |
| 43 | Источники звука на карте и музыка | Часть |
| 44 | Профили, конфигурация и локализация | Часть |
| 45 | Запись, проигрывание, перемотка и монтаж демо | Часть |
| 46 | Призраки и запись гонки | Часть |
| 47 | Экспорт видео | Часть |
| 48 | Снимки экрана | Часть |
| 49 | Редактор карт | Часть |
| 50 | Локальный сервер из меню | Часть |
| 51 | Обновления клиента и интеграции Discord и Steam | Открыто |
| 52 | Системные уведомления | Часть |
| 53 | Групповое наблюдение, масштаб и плавное движение камеры | Часть |
| 54 | Запасной шрифт и разметка текста | Часть |
| 55 | Общие и адресные предупреждения, основной игрок и Dummy | Проверено |
| 56 | Закрытие предупреждений и экспорт в MP4 | Часть |

## Файлы без привязки

| Оригинал | Номера групп |
| --- | --- |
| [engine/client/backend_egl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend_egl.cpp) | — |
| [engine/client/backend_threaded.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend_threaded.cpp) | — |
| [engine/client/blocklist_driver.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/blocklist_driver.cpp) | — |
| [engine/client/graphics_threaded_sprites.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/graphics_threaded_sprites.cpp) | — |
| [engine/client/sqlite.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/sqlite.cpp) | — |
| [engine/client/warning.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/warning.cpp) | — |
| [engine/shared/assertion_logger.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/assertion_logger.cpp) | — |
| [engine/shared/csv.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/csv.cpp) | — |
| [engine/shared/econ.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/econ.cpp) | — |
| [engine/shared/engine.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/engine.cpp) | — |
| [engine/shared/fifo.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/fifo.cpp) | — |
| [engine/shared/filecollection.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/filecollection.cpp) | — |
| [engine/shared/global_uuid_manager.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/global_uuid_manager.cpp) | — |
| [engine/shared/host_lookup.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/host_lookup.cpp) | — |
| [engine/shared/http_emscripten.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/http_emscripten.cpp) | — |
| [engine/shared/jobs.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/jobs.cpp) | — |
| [engine/shared/json.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/json.cpp) | — |
| [engine/shared/jsonwriter.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/jsonwriter.cpp) | — |
| [engine/shared/kernel.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/kernel.cpp) | — |
| [engine/shared/linereader.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/linereader.cpp) | — |
| [engine/shared/masterserver.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/masterserver.cpp) | — |
| [engine/shared/memheap.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/memheap.cpp) | — |
| [engine/shared/netban.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/netban.cpp) | — |
| [engine/shared/network_console.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_console.cpp) | — |
| [engine/shared/network_console_conn.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_console_conn.cpp) | — |
| [engine/shared/network_server.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_server.cpp) | — |
| [engine/shared/network_stun.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_stun.cpp) | — |
| [engine/shared/protocolglue.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocolglue.cpp) | — |
| [engine/shared/ringbuffer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/ringbuffer.cpp) | — |
| [engine/shared/sixup_translate_snapshot.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/sixup_translate_snapshot.cpp) | — |
| [engine/shared/storage.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/storage.cpp) | — |
| [engine/shared/stun.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/stun.cpp) | — |
| [engine/shared/teehistorian_ex.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/teehistorian_ex.cpp) | — |
| [engine/shared/translation_context.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/translation_context.cpp) | — |
| [engine/shared/uuid_manager.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/uuid_manager.cpp) | — |
| [engine/shared/video.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/video.cpp) | — |
| [engine/shared/websockets.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/websockets.cpp) | — |
| [game/client/assets.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/assets.cpp) | — |
| [game/client/component.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/component.cpp) | — |
| [game/client/prediction/entity.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entity.cpp) | — |
| [game/client/tooltips.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/tooltips.cpp) | — |
| [game/mapbugs.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/mapbugs.cpp) | — |
| [game/mapitems.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/mapitems.cpp) | — |
| [game/mapitems_ex.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/mapitems_ex.cpp) | — |
| [game/prng.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/prng.cpp) | — |

## Привязки к группам

| Оригинал | Номера групп |
| --- | --- |
| [engine/client/backend/backend_base.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/backend_base.cpp) | 29 |
| [engine/client/backend/glsl_shader_compiler.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/glsl_shader_compiler.cpp) | 29 |
| [engine/client/backend/null/backend_null.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/null/backend_null.cpp) | 29 |
| [engine/client/backend/opengl/backend_opengl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengl/backend_opengl.cpp) | 29 |
| [engine/client/backend/opengl/backend_opengl3.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengl/backend_opengl3.cpp) | 29 |
| [engine/client/backend/opengl/opengl_sl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengl/opengl_sl.cpp) | 29 |
| [engine/client/backend/opengl/opengl_sl_program.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengl/opengl_sl_program.cpp) | 29 |
| [engine/client/backend/opengles/backend_opengles.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengles/backend_opengles.cpp) | 29 |
| [engine/client/backend/opengles/backend_opengles3.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengles/backend_opengles3.cpp) | 29 |
| [engine/client/backend/opengles/opengles_sl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengles/opengles_sl.cpp) | 29 |
| [engine/client/backend/opengles/opengles_sl_program.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/opengles/opengles_sl_program.cpp) | 29 |
| [engine/client/backend/vulkan/backend_vulkan.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend/vulkan/backend_vulkan.cpp) | 29 |
| [engine/client/backend_sdl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/backend_sdl.cpp) | 52 |
| [engine/client/client.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp) | 3, 5, 6, 7, 9, 10, 22 |
| [engine/client/demoedit.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/demoedit.cpp) | 45 |
| [engine/client/discord.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/discord.cpp) | 51 |
| [engine/client/favorites.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/favorites.cpp) | 16 |
| [engine/client/friends.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp) | 16 |
| [engine/client/ghost.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/ghost.cpp) | 46 |
| [engine/client/graph.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/graph.cpp) | 40 |
| [engine/client/graphics_threaded.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/graphics_threaded.cpp) | 29, 48 |
| [engine/client/input.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/input.cpp) | 28, 31 |
| [engine/client/keyboard.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/keyboard.cpp) | 30 |
| [engine/client/keynames.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/keynames.cpp) | 30 |
| [engine/client/notifications.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/notifications.cpp) | 52 |
| [engine/client/serverbrowser.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp) | 13 |
| [engine/client/serverbrowser_http.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser_http.cpp) | 13 |
| [engine/client/serverbrowser_ping_cache.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser_ping_cache.cpp) | 13 |
| [engine/client/sixup_translate_system.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/sixup_translate_system.cpp) | 8 |
| [engine/client/smooth_time.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/smooth_time.cpp) | 5 |
| [engine/client/sound.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/sound.cpp) | 42 |
| [engine/client/steam.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/steam.cpp) | 51 |
| [engine/client/text.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/text.cpp) | 54 |
| [engine/client/updater.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/updater.cpp) | 51 |
| [engine/client/video.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/video.cpp) | 47, 56 |
| [engine/shared/compression.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/compression.cpp) | 1 |
| [engine/shared/config.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config.cpp) | 30, 44 |
| [engine/shared/console.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/console.cpp) | 30 |
| [engine/shared/datafile.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/datafile.cpp) | 17 |
| [engine/shared/demo.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/demo.cpp) | 45 |
| [engine/shared/http_curl.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/http_curl.cpp) | 7 |
| [engine/shared/huffman.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/huffman.cpp) | 1 |
| [engine/shared/map.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/map.cpp) | 17 |
| [engine/shared/network.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network.cpp) | 2 |
| [engine/shared/network_client.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_client.cpp) | 2 |
| [engine/shared/network_conn.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/network_conn.cpp) | 2 |
| [engine/shared/packer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/packer.cpp) | 1 |
| [engine/shared/protocol_ex.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex.cpp) | 3 |
| [engine/shared/serverinfo.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/serverinfo.cpp) | 13 |
| [engine/shared/snapshot.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/snapshot.cpp) | 4 |
| [game/client/animstate.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/animstate.cpp) | 33 |
| [game/client/components/background.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/background.cpp) | 18 |
| [game/client/components/binds.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/binds.cpp) | 30 |
| [game/client/components/broadcast.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/broadcast.cpp) | 36 |
| [game/client/components/camera.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp) | 32 |
| [game/client/components/censor.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/censor.cpp) | 35 |
| [game/client/components/chat.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp) | 15, 35, 39, 52 |
| [game/client/components/community_icons.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/community_icons.cpp) | 16 |
| [game/client/components/console.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp) | 9, 30 |
| [game/client/components/controls.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp) | 11, 28, 31 |
| [game/client/components/countryflags.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/countryflags.cpp) | 14 |
| [game/client/components/damageind.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/damageind.cpp) | 41 |
| [game/client/components/debughud.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/debughud.cpp) | 40 |
| [game/client/components/effects.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/effects.cpp) | 34, 41 |
| [game/client/components/emoticon.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/emoticon.cpp) | 36 |
| [game/client/components/envelope_state.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/envelope_state.cpp) | 19 |
| [game/client/components/flow.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/flow.cpp) | 41 |
| [game/client/components/freezebars.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/freezebars.cpp) | 38 |
| [game/client/components/ghost.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/ghost.cpp) | 46 |
| [game/client/components/hud.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/hud.cpp) | 38, 39 |
| [game/client/components/important_alert.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/important_alert.cpp) | 52, 55, 56 |
| [game/client/components/infomessages.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/infomessages.cpp) | 36 |
| [game/client/components/items.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/items.cpp) | 26 |
| [game/client/components/key_binder.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/key_binder.cpp) | 30 |
| [game/client/components/local_server.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/local_server.cpp) | 50 |
| [game/client/components/mapimages.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapimages.cpp) | 18 |
| [game/client/components/maplayers.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/maplayers.cpp) | 18 |
| [game/client/components/mapsounds.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/mapsounds.cpp) | 43 |
| [game/client/components/menu_background.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menu_background.cpp) | 12 |
| [game/client/components/menus.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp) | 12 |
| [game/client/components/menus_browser.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp) | 14 |
| [game/client/components/menus_demo.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp) | 45 |
| [game/client/components/menus_ingame.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp) | 12, 15, 37 |
| [game/client/components/menus_ingame_touch_controls.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp) | 31 |
| [game/client/components/menus_settings.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings.cpp) | 14, 44 |
| [game/client/components/menus_settings_appearance.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp) | 44 |
| [game/client/components/menus_settings_assets.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp) | 44 |
| [game/client/components/menus_settings_controls.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp) | 44 |
| [game/client/components/menus_settings_credits.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_credits.cpp) | 44 |
| [game/client/components/menus_settings_ddnet.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp) | 44 |
| [game/client/components/menus_settings_general.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp) | 44 |
| [game/client/components/menus_settings_graphics.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp) | 44 |
| [game/client/components/menus_settings_language.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_language.cpp) | 44 |
| [game/client/components/menus_settings_player.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp) | 44 |
| [game/client/components/menus_settings_sound.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp) | 44 |
| [game/client/components/menus_settings_tee.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp) | 44 |
| [game/client/components/menus_settings_tee7.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp) | 34, 44 |
| [game/client/components/menus_start.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp) | 12 |
| [game/client/components/motd.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/motd.cpp) | 36 |
| [game/client/components/multiview.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/multiview.cpp) | 53 |
| [game/client/components/nameplates.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/nameplates.cpp) | 33, 39 |
| [game/client/components/particles.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/particles.cpp) | 41 |
| [game/client/components/players.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/players.cpp) | 15, 33 |
| [game/client/components/race_demo.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/race_demo.cpp) | 46 |
| [game/client/components/scoreboard.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp) | 14, 38 |
| [game/client/components/skins.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/skins.cpp) | 33 |
| [game/client/components/skins7.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/skins7.cpp) | 34 |
| [game/client/components/sounds.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/sounds.cpp) | 42, 43 |
| [game/client/components/spectator.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp) | 32 |
| [game/client/components/statboard.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/statboard.cpp) | 40 |
| [game/client/components/touch_controls.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/touch_controls.cpp) | 31 |
| [game/client/components/voting.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/voting.cpp) | 37, 52 |
| [game/client/gameclient.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/gameclient.cpp) | 10, 11, 22 |
| [game/client/laser_data.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/laser_data.cpp) | 26 |
| [game/client/lineinput.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/lineinput.cpp) | 35 |
| [game/client/pickup_data.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/pickup_data.cpp) | 26 |
| [game/client/prediction/entities/character.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/character.cpp) | 23, 24, 26 |
| [game/client/prediction/entities/door.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/door.cpp) | 25, 26 |
| [game/client/prediction/entities/dragger.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/dragger.cpp) | 26, 27 |
| [game/client/prediction/entities/laser.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/laser.cpp) | 26 |
| [game/client/prediction/entities/pickup.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/pickup.cpp) | 26, 27 |
| [game/client/prediction/entities/plasma.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/plasma.cpp) | 26, 27 |
| [game/client/prediction/entities/projectile.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/entities/projectile.cpp) | 26 |
| [game/client/prediction/gameworld.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/prediction/gameworld.cpp) | 25 |
| [game/client/projectile_data.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/projectile_data.cpp) | 26 |
| [game/client/race.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/race.cpp) | 46 |
| [game/client/render.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/render.cpp) | 33, 34 |
| [game/client/sixup_translate_connless.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/sixup_translate_connless.cpp) | 8 |
| [game/client/sixup_translate_game.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/sixup_translate_game.cpp) | 8 |
| [game/client/sixup_translate_snapshot.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/sixup_translate_snapshot.cpp) | 8 |
| [game/client/skin.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/skin.cpp) | 33 |
| [game/client/ui.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/ui.cpp) | 12 |
| [game/client/ui_listbox.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/ui_listbox.cpp) | 12 |
| [game/client/ui_popups.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/ui_popups.cpp) | 12 |
| [game/client/ui_rect.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/ui_rect.cpp) | 12 |
| [game/client/ui_scrollregion.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/ui_scrollregion.cpp) | 12 |
| [game/collision.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/collision.cpp) | 20, 24 |
| [game/editor/auto_map.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/auto_map.cpp) | 49 |
| [game/editor/component.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/component.cpp) | 49 |
| [game/editor/editor.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor.cpp) | 49 |
| [game/editor/editor_actions.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_actions.cpp) | 49 |
| [game/editor/editor_history.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_history.cpp) | 49 |
| [game/editor/editor_object.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_object.cpp) | 49 |
| [game/editor/editor_props.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_props.cpp) | 49 |
| [game/editor/editor_server_settings.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_server_settings.cpp) | 49 |
| [game/editor/editor_trackers.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_trackers.cpp) | 49 |
| [game/editor/editor_ui.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/editor_ui.cpp) | 49 |
| [game/editor/envelope_editor.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/envelope_editor.cpp) | 49 |
| [game/editor/explanations.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/explanations.cpp) | 49 |
| [game/editor/file_browser.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/file_browser.cpp) | 49 |
| [game/editor/font_typer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/font_typer.cpp) | 49 |
| [game/editor/layer_selector.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/layer_selector.cpp) | 49 |
| [game/editor/map_grid.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/map_grid.cpp) | 49 |
| [game/editor/map_object.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/map_object.cpp) | 49 |
| [game/editor/map_view.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/map_view.cpp) | 49 |
| [game/editor/mapitems/envelope.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/envelope.cpp) | 49 |
| [game/editor/mapitems/envelope_evaluator.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/envelope_evaluator.cpp) | 49 |
| [game/editor/mapitems/image.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/image.cpp) | 49 |
| [game/editor/mapitems/layer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer.cpp) | 49 |
| [game/editor/mapitems/layer_front.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_front.cpp) | 49 |
| [game/editor/mapitems/layer_game.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_game.cpp) | 49 |
| [game/editor/mapitems/layer_group.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_group.cpp) | 49 |
| [game/editor/mapitems/layer_quads.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_quads.cpp) | 49 |
| [game/editor/mapitems/layer_sounds.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_sounds.cpp) | 49 |
| [game/editor/mapitems/layer_speedup.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_speedup.cpp) | 49 |
| [game/editor/mapitems/layer_switch.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_switch.cpp) | 49 |
| [game/editor/mapitems/layer_tele.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_tele.cpp) | 49 |
| [game/editor/mapitems/layer_tiles.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_tiles.cpp) | 49 |
| [game/editor/mapitems/layer_tune.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/layer_tune.cpp) | 49 |
| [game/editor/mapitems/map.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/map.cpp) | 49 |
| [game/editor/mapitems/map_io.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/map_io.cpp) | 49 |
| [game/editor/mapitems/sound.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/mapitems/sound.cpp) | 49 |
| [game/editor/popups.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/popups.cpp) | 49 |
| [game/editor/prompt.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/prompt.cpp) | 49 |
| [game/editor/proof_mode.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/proof_mode.cpp) | 49 |
| [game/editor/quad_art.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/quad_art.cpp) | 49 |
| [game/editor/quad_knife.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/quad_knife.cpp) | 49 |
| [game/editor/quick_actions.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/quick_actions.cpp) | 49 |
| [game/editor/references.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/references.cpp) | 49 |
| [game/editor/smooth_value.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/smooth_value.cpp) | 49 |
| [game/editor/tile_art.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/editor/tile_art.cpp) | 49 |
| [game/gamecore.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/gamecore.cpp) | 20, 21 |
| [game/layers.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/layers.cpp) | 18 |
| [game/localization.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/localization.cpp) | 44 |
| [game/map/envelope_extrema.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/map/envelope_extrema.cpp) | 19 |
| [game/map/map_renderer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/map/map_renderer.cpp) | 18 |
| [game/map/render_component.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/map/render_component.cpp) | 18 |
| [game/map/render_layer.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/map/render_layer.cpp) | 18 |
| [game/map/render_map.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/map/render_map.cpp) | 18, 19 |
| [game/teamscore.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/teamscore.cpp) | 21 |

Обновление из `rust-client` командой `python3 tests/client_inventory.py`. Для сверки без записи добавьте `--check`.
