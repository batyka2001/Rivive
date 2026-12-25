# Проверка браузера серверов

Сверка выполнена против DDNet 20.4 ревизии `81a2cb137`. Проверены отдельные сценарии браузера. Совпадение всех строк в тестовом наборе не доказывает полное совпадение поведения на произвольном списке.

## Сравнение на одинаковых входных данных

[Генератор эталона](../tests/browser_reference.py) извлекает из [serverbrowser.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp) функции сравнения, код выбора сортировки, обёртку направления, вычисление задержки и подсчёт игроков. Для компиляции теста используются упрощённые структуры с полями, которые читают эти функции. Генератор запускает C++ во временной папке. [Проверка на Rust](../src/desktop/browser/reference.rs) работает с [сохранённым эталоном](../tests/fixtures/ddnet_browser_81a2cb137.txt) без запуска компилятора C++ при сборке клиента.

| Вход и проверка | Код DDNet | Реализация Rust | Сравнений |
| --- | --- | --- | ---: |
| Девять серверов, семь заголовков и три направления. Включены пустые серверы, друзья, избранное, полностью равные строки и пинг 99, 100, 199 и 200 мс | [SortCompare](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L361) и [выбор порядка](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L667) | [ordering.rs](../src/desktop/browser/ordering.rs) | 21 |
| Все пары из 11 кодов регионов, включая Китай, Антарктиду и неизвестное значение | [EstimateLatency и ParseLocation](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L2453) | [Location](../src/desktop/browser/ordering.rs) | 121 |
| Пять клиентов, включая подключающихся игроков и зрителей, во всех сочетаниях двух фильтров. Имя `(connecting)` с непустым кланом остаётся в счётчике | [UpdateServerFilteredPlayers](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L1660) | [Filters::count](../src/desktop/browser/filters.rs) | 4 |

Запуск из каталога `rust-client` с доступным соседним деревом DDNet и `g++`:

```sh
python3 tests/browser_reference.py --check
cargo test --locked --release --bin rivive original_browser_reference
```

## Отдельные проверки Rivive

| Возможность | Основание в DDNet | Проверка | Что остаётся |
| --- | --- | --- | --- |
| Общий пинг для разных портов и минимум по нескольким IP | [SetLatency](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L833), [CachePing и GetPing](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser_ping_cache.cpp) | [latency.rs](../src/desktop/browser/latency.rs) проверяет IPv4 и IPv6, перезапуск, повреждённый файл, ограничение размера и тайм-аут отдельного порта | У Rivive собственный JSON на 2048 адресов, импорта базы DDNet SQLite нет |
| Значки в списке и фильтрах | [CCommunityIcons](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/community_icons.cpp) | [icons.rs](../src/desktop/browser/icons.rs) проверяет адрес источника, хеш, размер изображения и прозрачность. [Проверка окна](../tests/community_gui.sh) дожидается файла по хешу из актуального справочника | Сторонние адреса загрузки не используются |
| Очки, отметка финиша и скрытие пройденных карт | [ParseCommunityFinishes](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L1523) и [HasRank](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L1821) | [ranks.rs](../src/desktop/browser/ranks.rs) проверяет точное имя карты, сообщество и смену ника. В сети используется тестовый ник `RiviveTest` | Положительный финиш проверен на подготовленном ответе, реальный ник пользователя не отправлялся |
| Справочник, исключения и вкладки | [LoadDDNetServers](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L1550) | [communities.rs](../src/desktop/browser/communities.rs) и [панель](images/communities.png) | Нет полной сверки всех комбинаций фильтров с оригинальным интерфейсом |
| Группы избранного и прямой запрос к частному серверу | [favorites.cpp](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/favorites.cpp) | [favorites.rs](../src/desktop/browser/favorites.rs) и локальный сервер DDNet | Проверены прямые запросы 0.6 и 0.7 и сохранение смешанной группы. Сравнение смешанных групп с оригиналом остаётся открытым |

Время отклика измеряется отдельно от оценки по региону. Значение 999 для неизвестного региона применяется при совместной сортировке, а в интерфейсе на его месте показан прочерк. Сортировка по стране в Rivive не входит в семь колонок теста оригинала.
