# Сверка меню с DDNet 20.4

Список для ручной проверки по ревизии `81a2cb137`. Обновление из каталога `rust-client` командой `python3 tests/menu_inventory.py`. Для проверки добавьте `--check`.

В таблице учтены обращения к `g_Config` и вызовы функций элементов интерфейса в исходниках. Сопоставление ищет имена в [строках настроек](../src/desktop/settings/rows.rs), [HUD](../src/desktop/hud.rs), [наборах ресурсов](../src/desktop/settings/packs.rs) и учитывает отдельно перечисленные поля профиля и выбор экрана. Совпадение может относиться к другой вкладке. Прочие имена могут быть доступны в F1 или отдельных окнах. Поведение проверяется отдельно в [журнале переноса](PORT.md).

Один вызов может создавать целую группу кнопок. Условные ветки включены вместе. Динамические подписи, многострочные выражения и вспомогательные функции требуют ручной проверки. Знак «—» в столбце подписи означает, что на строке вызова нет буквальной строки Localize. Количество вызовов и совпадений не служит процентом готовности.

| Компонент | Вызовы | Имена с совпадением | Прочие имена |
| --- | ---: | ---: | ---: |
| [menus](#menus) | 73 | 11 | 9 |
| [menus_browser](#menus_browser) | 43 | 2 | 24 |
| [menus_demo](#menus_demo) | 32 | 4 | 5 |
| [menus_ingame](#menus_ingame) | 48 | 7 | 4 |
| [menus_ingame_touch_controls](#menus_ingame_touch_controls) | 60 | 0 | 0 |
| [menus_settings](#menus_settings) | 3 | 1 | 0 |
| [menus_settings_appearance](#menus_settings_appearance) | 79 | 81 | 1 |
| [menus_settings_assets](#menus_settings_assets) | 4 | 6 | 0 |
| [menus_settings_controls](#menus_settings_controls) | 16 | 9 | 1 |
| [menus_settings_credits](#menus_settings_credits) | 1 | 0 | 0 |
| [menus_settings_ddnet](#menus_settings_ddnet) | 35 | 26 | 1 |
| [menus_settings_general](#menus_settings_general) | 19 | 17 | 0 |
| [menus_settings_graphics](#menus_settings_graphics) | 10 | 9 | 10 |
| [menus_settings_language](#menus_settings_language) | 0 | 0 | 1 |
| [menus_settings_player](#menus_settings_player) | 6 | 6 | 0 |
| [menus_settings_sound](#menus_settings_sound) | 15 | 15 | 0 |
| [menus_settings_tee](#menus_settings_tee) | 19 | 14 | 4 |
| [menus_settings_tee7](#menus_settings_tee7) | 13 | 0 | 2 |
| [menus_start](#menus_start) | 17 | 2 | 3 |
| [scoreboard](#scoreboard) | 8 | 5 | 1 |

## menus

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp)

**Имена с совпадением**

`cl_confirm_quit_time`, `cl_skip_start_menu`, `cl_threadsoundloading`, `cl_video_showchat`, `cl_video_showhud`, `cl_video_sound_enable`, `gfx_refresh_rate`, `gfx_vsync`, `player_name`, `snd_enable`, `snd_enable_music`

**Прочие имена**

`br_indicate_finished`, `cl_background_entities`, `cl_editor`, `cl_show_welcome`, `debug`, `password`, `ui_color`, `ui_page`, `ui_unread_news`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [122](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L122) | `DoButtonLogic` | — | — |
| [160](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L160) | `DoButtonLogic` | — | — |
| [249](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L249) | `DoButtonLogic` | — | — |
| [262](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L262) | `DoButtonLogic` | — | — |
| [280](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L280) | `DoButtonLogic` | — | — |
| [308](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L308) | `DoButtonLogic` | — | — |
| [335](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L335) | `DoButton_Menu` | — | — |
| [359](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L359) | `DoButton_CheckBox` | — | — |
| [371](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L371) | `DoButton_ColorPicker` | — | — |
| [374](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L374) | `DoButton_Menu` | Reset | — |
| [395](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L395) | `DoButtonLogic` | — | — |
| [417](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L417) | `DoButton_CheckBox_Common` | — | — |
| [427](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L427) | `DoButton_CheckBox_Common` | — | — |
| [434](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L434) | `DoButton_CheckBox_Common` | — | — |
| [464](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L464) | `DoButton_MenuTab` | — | — |
| [480](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L480) | `DoButton_MenuTab` | — | — |
| [489](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L489) | `DoButton_MenuTab` | — | — |
| [500](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L500) | `DoButton_MenuTab` | — | — |
| [536](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L536) | `DoButton_MenuTab` | — | — |
| [546](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L546) | `DoButton_MenuTab` | — | — |
| [554](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L554) | `DoButton_MenuTab` | — | — |
| [562](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L562) | `DoButton_MenuTab` | — | — |
| [601](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L601) | `DoButton_MenuTab` | — | — |
| [623](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L623) | `DoButton_MenuTab` | Game | — |
| [628](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L628) | `DoButton_MenuTab` | Players | — |
| [633](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L633) | `DoButton_MenuTab` | Server info | — |
| [638](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L638) | `DoButton_MenuTab` | Browser | — |
| [645](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L645) | `DoButton_MenuTab` | Ghost | — |
| [652](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L652) | `DoButton_MenuTab` | Call vote | — |
| [666](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L666) | `DoButton_MenuTab` | — | — |
| [1331](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1331) | `DoButton_Menu` | — | — |
| [1343](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1343) | `DoButton_Menu` | — | — |
| [1350](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1350) | `DoButton_Menu` | — | — |
| [1383](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1383) | `DoButton_Menu` | No | — |
| [1387](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1387) | `DoButton_Menu` | Yes | — |
| [1411](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1411) | `DoButton_Menu` | Abort | — |
| [1421](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1421) | `DoButton_Menu` | Try again | — |
| [1435](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1435) | `DoClearableEditBox` | — | — |
| [1464](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1464) | `DoButtonLogic` | — | — |
| [1485](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1485) | `DoButton_Menu` | Ok | — |
| [1502](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1502) | `DoButton_Menu` | Abort | — |
| [1506](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1506) | `DoButton_Menu` | Ok | — |
| [1556](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1556) | `DoEditBox` | — | — |
| [1570](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1570) | `DoButton_Menu` | Abort | — |
| [1577](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1577) | `DoButton_Menu` | Ok | — |
| [1611](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1611) | `DoButton_CheckBox` | Show chat | `cl_video_showchat` |
| [1614](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1614) | `DoButton_CheckBox` | Use sounds | `cl_video_sound_enable` |
| [1621](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1621) | `DoButton_CheckBox` | Show ingame HUD | `cl_video_showhud` |
| [1629](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1629) | `DoButton_FontIcon` | — | — |
| [1637](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1637) | `DoButton_FontIcon` | — | — |
| [1645](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1645) | `DoButton_FontIcon` | — | — |
| [1660](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1660) | `DoEditBox` | — | — |
| [1691](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1691) | `DoButton_Menu` | Videos directory | — |
| [1697](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1697) | `DoButton_Menu` | Ok | — |
| [1725](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1725) | `DoButton_Menu` | Join Tutorial Server | — |
| [1733](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1733) | `DoButton_Menu` | Skip Tutorial | — |
| [1748](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1748) | `DoButton_CheckBox` | — | `br_indicate_finished` |
| [1761](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1761) | `DoEditBox` | — | — |
| [1943](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1943) | `DoButton_Menu` | Cancel | — |
| [1962](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1962) | `DoButton_Menu` | No | — |
| [1969](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1969) | `DoButton_Menu` | Yes | — |
| [1978](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1978) | `DoButton_Menu` | Cancel | — |
| [1998](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L1998) | `DoButton_Menu` | — | — |
| [2018](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2018) | `DoButton_Menu` | No | — |
| [2022](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2022) | `DoButton_Menu` | Yes | — |
| [2050](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2050) | `DoClearableEditBox` | — | — |
| [2059](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2059) | `DoButton_Menu` | — | — |
| [2128](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2128) | `DoButton_Menu` | Abort | — |
| [2244](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2244) | `DoButton_Menu` | Abort | — |
| [2411](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2411) | `DoBackButton` | — | — |
| [2516](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2516) | `DoButton_CheckBox_Common` | — | — |
| [2518](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2518) | `DoButton_CheckBox_Common` | — | — |
| [2520](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus.cpp#L2520) | `DoButton_CheckBox_Common` | — | — |

## menus_browser

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp)

**Имена с совпадением**

`cl_confirm_disconnect_time`, `ui_colorize_gametype`

**Прочие имена**

`br_exclude_string`, `br_filter_connecting_players`, `br_filter_country`, `br_filter_country_index`, `br_filter_empty`, `br_filter_friends`, `br_filter_full`, `br_filter_gametype`, `br_filter_gametype_strict`, `br_filter_login`, `br_filter_pw`, `br_filter_serveraddress`, `br_filter_spectators`, `br_filter_string`, `br_filter_unfinished_map`, `br_indicate_finished`, `br_sort`, `br_sort_order`, `cl_dummy`, `cl_friends_ignore_clan`, `ui_colorize_ping`, `ui_page`, `ui_server_address`, `ui_toolbox_page`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [173](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L173) | `DoButton_GridHeader` | — | — |
| [225](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L225) | `DoButton_Menu` | Start and connect to local server | — |
| [256](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L256) | `DoButton_Menu` | Reset filter | — |
| [358](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L358) | `DoButtonLogic` | — | — |
| [551](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L551) | `DoClearableEditBox` | — | — |
| [580](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L580) | `DoClearableEditBox` | — | — |
| [611](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L611) | `DoClearableEditBox` | — | — |
| [636](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L636) | `DoButton_Menu` | — | — |
| [651](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L651) | `DoButton_Menu` | — | — |
| [691](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L691) | `DoButton_CheckBox` | Has people playing | `br_filter_empty` |
| [695](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L695) | `DoButton_CheckBox` | Count players only | `br_filter_spectators` |
| [699](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L699) | `DoButton_CheckBox` | Server not full | `br_filter_full` |
| [703](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L703) | `DoButton_CheckBox` | Show friends only | `br_filter_friends` |
| [707](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L707) | `DoButton_CheckBox` | No password | `br_filter_pw` |
| [711](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L711) | `DoButton_CheckBox` | No login required | `br_filter_login` |
| [715](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L715) | `DoButton_CheckBox` | Strict gametype filter | `br_filter_gametype_strict` |
| [723](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L723) | `DoEditBox` | — | — |
| [733](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L733) | `DoEditBox` | — | — |
| [741](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L741) | `DoButton_CheckBox` | Player country: | `br_filter_country` |
| [749](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L749) | `DoButtonLogic` | — | `br_filter_country_index` |
| [761](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L761) | `DoButton_CheckBox` | Filter connecting players | `br_filter_connecting_players` |
| [768](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L768) | `DoButton_CheckBox` | Indicate map finish | `br_indicate_finished` |
| [778](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L778) | `DoButton_CheckBox` | Unfinished map | `br_filter_unfinished_map` |
| [808](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L808) | `DoButton_MenuTab` | Countries | — |
| [814](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L814) | `DoButton_MenuTab` | Types | — |
| [830](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L830) | `DoButton_Menu` | Reset filter | — |
| [903](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L903) | `DoButtonLogic` | — | — |
| [1051](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1051) | `DoButton_Favorite` | — | — |
| [1186](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1186) | `DoButton_Menu` | Copy info | — |
| [1208](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1208) | `DoButton_CheckBox_Tristate` | Favorite | — |
| [1227](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1227) | `DoButton_CheckBox_Tristate` | Leak IP | — |
| [1350](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1350) | `DoButtonLogic` | — | — |
| [1509](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1509) | `DoButtonLogic` | — | — |
| [1534](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1534) | `DoButtonLogic` | — | — |
| [1566](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1566) | `DoButtonLogic` | — | — |
| [1602](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1602) | `DoButtonLogic` | — | — |
| [1627](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1627) | `DoButtonLogic` | — | — |
| [1696](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1696) | `DoEditBox` | — | — |
| [1704](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1704) | `DoEditBox` | — | — |
| [1709](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1709) | `DoButton_Menu` | Add clan | — |
| [1760](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1760) | `DoButton_MenuTab` | — | `ui_toolbox_page` |
| [1767](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1767) | `DoButton_MenuTab` | — | `ui_toolbox_page` |
| [1774](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_browser.cpp#L1774) | `DoButton_MenuTab` | — | `ui_toolbox_page` |

## menus_demo

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp)

**Имена с совпадением**

`cl_confirm_disconnect_time`, `cl_demo_keyboard_shortcuts`, `cl_demo_show_pause`, `cl_demo_show_speed`

**Прочие имена**

`br_demo_fetch_info`, `br_demo_sort`, `br_demo_sort_order`, `cl_demo_slice_begin`, `cl_demo_slice_end`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [402](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L402) | `DoButtonLogic` | — | — |
| [543](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L543) | `DoButton_FontIcon` | — | — |
| [561](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L561) | `DoButton_FontIcon` | — | — |
| [572](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L572) | `DoButton_FontIcon` | — | — |
| [603](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L603) | `DoDropDown` | — | — |
| [611](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L611) | `DoButton_FontIcon` | — | — |
| [621](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L621) | `DoButton_FontIcon` | — | — |
| [631](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L631) | `DoButton_FontIcon` | — | — |
| [641](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L641) | `DoButton_FontIcon` | — | — |
| [651](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L651) | `DoButton_FontIcon` | — | — |
| [661](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L661) | `DoButton_FontIcon` | — | — |
| [669](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L669) | `DoButton_FontIcon` | — | — |
| [682](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L682) | `DoButton_FontIcon` | — | — |
| [699](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L699) | `DoButton_FontIcon` | — | — |
| [721](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L721) | `DoButton_FontIcon` | — | — |
| [734](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L734) | `DoButton_FontIcon` | — | — |
| [746](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L746) | `DoButton_FontIcon` | — | `cl_demo_keyboard_shortcuts` |
| [758](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L758) | `DoButton_FontIcon` | — | — |
| [844](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L844) | `DoEditBox` | — | — |
| [853](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L853) | `DoButton_CheckBox` | Remove chat | — |
| [859](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L859) | `DoButton_CheckBox` | Render cut to video | — |
| [871](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L871) | `DoButton_Menu` | Abort | — |
| [876](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L876) | `DoButton_Menu` | Ok | — |
| [1248](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1248) | `DoButton_GridHeader` | — | `br_demo_sort` |
| [1514](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1514) | `DoEditBox_Search` | — | — |
| [1528](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1528) | `DoButton_Menu` | — | — |
| [1543](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1543) | `DoButton_CheckBox` | Fetch Info | `br_demo_fetch_info` |
| [1558](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1558) | `DoButton_Menu` | Demos directory | — |
| [1575](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1575) | `DoButton_Menu` | — | — |
| [1641](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1641) | `DoButton_Menu` | — | — |
| [1666](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1666) | `DoButton_Menu` | — | — |
| [1688](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_demo.cpp#L1688) | `DoButton_Menu` | — | — |

## menus_ingame

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp)

**Имена с совпадением**

`cl_confirm_disconnect_time`, `cl_race_ghost_save_best`, `cl_show_chat_friends`, `cl_spec_auto_sync`, `cl_touch_controls`, `gh_sort`, `gh_sort_order`

**Прочие имена**

`cl_dummy`, `sv_solo_server`, `ui_close_window_after_changing_setting`, `ui_page`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [61](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L61) | `DoButton_Menu` | Disconnect | — |
| [96](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L96) | `DoButton_Menu` | Connect Dummy | — |
| [101](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L101) | `DoButton_Menu` | Connect Dummy | — |
| [106](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L106) | `DoButton_Menu` | Connecting dummy | — |
| [108](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L108) | `DoButton_Menu` | Disconnect Dummy | — |
| [132](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L132) | `DoButton_Menu` | Stop record | — |
| [155](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L155) | `DoButton_Menu` | Spectate | — |
| [172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L172) | `DoButton_Menu` | Join red | — |
| [184](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L184) | `DoButton_Menu` | Join blue | — |
| [198](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L198) | `DoButton_Menu` | Join game | — |
| [212](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L212) | `DoButton_Menu` | Kill | — |
| [228](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L228) | `DoButton_Menu` | Pause | — |
| [245](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L245) | `DoButton_FontIcon` | — | — |
| [257](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L257) | `DoButton_CheckBox` | Edit touch controls | — |
| [282](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L282) | `DoButton_Menu` | Close | — |
| [290](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L290) | `DoButton_Menu` | Remote console | — |
| [298](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L298) | `DoButton_Menu` | Console | — |
| [570](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L570) | `DoButtonLogic` | — | — |
| [589](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L589) | `DoButton_Toggle` | — | — |
| [590](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L590) | `DoButton_Toggle` | — | — |
| [599](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L599) | `DoButton_Toggle` | — | — |
| [600](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L600) | `DoButton_Toggle` | — | — |
| [608](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L608) | `DoButton_Toggle` | — | — |
| [681](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L681) | `DoButtonLogic` | — | — |
| [692](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L692) | `DoButton_Menu` | Copy info | — |
| [714](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L714) | `DoButton_CheckBox` | Favorite | — |
| [970](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L970) | `DoButton_MenuTab` | Change settings | — |
| [975](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L975) | `DoButton_MenuTab` | Kick player | — |
| [979](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L979) | `DoButton_MenuTab` | Move player to spectators | — |
| [997](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L997) | `DoEditBox_Search` | — | — |
| [1013](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1013) | `DoButton_Menu` | Call vote | — |
| [1058](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1058) | `DoEditBox` | — | — |
| [1085](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1085) | `DoButton_Menu` | Force vote | — |
| [1118](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1118) | `DoButton_Menu` | Remove | — |
| [1136](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1136) | `DoButton_Menu` | Add | — |
| [1142](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1142) | `DoEditBox` | — | — |
| [1145](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1145) | `DoEditBox` | — | — |
| [1164](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1164) | `DoButton_MenuTab` | — | `ui_page` |
| [1172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1172) | `DoButton_MenuTab` | — | `ui_page` |
| [1180](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1180) | `DoButton_MenuTab` | — | `ui_page` |
| [1215](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1215) | `DoButton_MenuTab` | — | `ui_page` |
| [1415](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1415) | `DoButton_GridHeader` | — | `gh_sort` |
| [1531](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1531) | `DoButton_FontIcon` | — | — |
| [1540](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1540) | `DoButton_Menu` | Ghosts directory | — |
| [1555](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1555) | `DoButton_Menu` | — | — |
| [1600](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1600) | `DoButton_Menu` | — | — |
| [1620](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1620) | `DoButton_Menu` | Delete | — |
| [1640](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame.cpp#L1640) | `DoButton_Menu` | Save | — |

## menus_ingame_touch_controls

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp)

**Имена с совпадением**

—

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [72](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L72) | `DoButton_MenuTab` | Layout | — |
| [76](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L76) | `DoButton_MenuTab` | Visibility | — |
| [80](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L80) | `DoButton_MenuTab` | Behavior | — |
| [104](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L104) | `DoButton_Menu` | Save changes | — |
| [128](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L128) | `DoButton_Menu` | Discard changes | — |
| [147](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L147) | `DoButton_Menu` | Delete | — |
| [157](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L157) | `DoButton_Menu` | Duplicate | — |
| [174](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L174) | `DoButton_Menu` | Deselect | — |
| [202](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L202) | `DoClearableEditBox` | — | — |
| [212](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L212) | `DoClearableEditBox` | — | — |
| [221](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L221) | `DoClearableEditBox` | — | — |
| [230](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L230) | `DoClearableEditBox` | — | — |
| [266](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L266) | `DoDropDown` | — | — |
| [294](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L294) | `DoDropDown` | — | — |
| [306](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L306) | `DoButton_FontIcon` | — | — |
| [320](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L320) | `DoClearableEditBox` | — | — |
| [332](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L332) | `DoClearableEditBox` | — | — |
| [347](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L347) | `DoButton_Menu` | — | — |
| [349](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L349) | `DoButton_Menu` | — | — |
| [351](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L351) | `DoButton_Menu` | — | — |
| [374](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L374) | `DoDropDown` | — | — |
| [382](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L382) | `DoButton_FontIcon` | — | — |
| [396](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L396) | `DoButton_FontIcon` | — | — |
| [410](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L410) | `DoButton_FontIcon` | — | — |
| [438](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L438) | `DoButton_FontIcon` | — | — |
| [448](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L448) | `DoButton_FontIcon` | — | — |
| [478](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L478) | `DoClearableEditBox` | — | — |
| [498](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L498) | `DoClearableEditBox` | — | — |
| [521](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L521) | `DoButton_Menu` | — | — |
| [523](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L523) | `DoButton_Menu` | — | — |
| [525](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L525) | `DoButton_Menu` | — | — |
| [543](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L543) | `DoButton_FontIcon` | — | — |
| [592](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L592) | `DoButton_FontIcon` | — | — |
| [610](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L610) | `DoButton_Menu` | Included | — |
| [616](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L616) | `DoButton_Menu` | Excluded | — |
| [622](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L622) | `DoButton_Menu` | Ignore | — |
| [647](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L647) | `DoButton_FontIcon` | — | — |
| [658](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L658) | `DoButton_Menu` | New button | — |
| [673](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L673) | `DoButton_Menu` | Select button by touch | — |
| [690](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L690) | `DoClearableEditBox` | — | — |
| [751](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L751) | `DoButton_GridHeader` | — | — |
| [892](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L892) | `DoButton_Menu` | Reset filter | — |
| [905](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L905) | `DoButton_MenuTab` | File | — |
| [909](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L909) | `DoButton_MenuTab` | Buttons | — |
| [913](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L913) | `DoButton_MenuTab` | Settings | — |
| [917](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L917) | `DoButton_MenuTab` | Preview | — |
| [930](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L930) | `DoLine_ColorPicker` | Active color | — |
| [938](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L938) | `DoLine_ColorPicker` | Inactive color | — |
| [960](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L960) | `DoDropDown` | — | — |
| [976](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L976) | `DoDropDown` | — | — |
| [996](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L996) | `DoButton_FontIcon` | — | — |
| [1006](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1006) | `DoButton_CheckBox` | Show all buttons | — |
| [1027](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1027) | `DoButton_CheckBox` | — | — |
| [1035](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1035) | `DoButton_CheckBox` | — | — |
| [1058](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1058) | `DoButton_FontIcon` | — | — |
| [1070](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1070) | `DoButton_Menu` | Save changes | — |
| [1097](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1097) | `DoButton_Menu` | Discard changes | — |
| [1107](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1107) | `DoButton_Menu` | Reset to defaults | — |
| [1120](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1120) | `DoButton_Menu` | Import from clipboard | — |
| [1130](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_ingame_touch_controls.cpp#L1130) | `DoButton_Menu` | Export to clipboard | — |

## menus_settings

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings.cpp)

**Имена с совпадением**

`ui_settings_page`

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [61](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings.cpp#L61) | `DoButton_MenuTab` | — | `ui_settings_page` |
| [145](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings.cpp#L145) | `DoButton_Menu` | Restart | — |
| [395](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings.cpp#L395) | `DoScrollbarH` | — | — |

## menus_settings_appearance

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp)

**Имена с совпадением**

`cl_authed_player_color`, `cl_chat_background_color`, `cl_chat_old`, `cl_chat_size`, `cl_chat_teamcolors`, `cl_chat_width`, `cl_direction_size`, `cl_freezebars_alpha_inside_freeze`, `cl_hook_coll_alpha`, `cl_hook_coll_color_hookable_coll`, `cl_hook_coll_color_no_coll`, `cl_hook_coll_color_tee_coll`, `cl_hook_coll_size`, `cl_hook_coll_size_other`, `cl_hook_coll_tip_color`, `cl_kill_message_highlight_color`, `cl_kill_message_normal_color`, `cl_laser_door_inner_color`, `cl_laser_door_outline_color`, `cl_laser_dragger_inner_color`, `cl_laser_dragger_outline_color`, `cl_laser_freeze_inner_color`, `cl_laser_freeze_outline_color`, `cl_laser_rifle_inner_color`, `cl_laser_rifle_outline_color`, `cl_laser_sg_inner_color`, `cl_laser_sg_outline_color`, `cl_message_client_color`, `cl_message_color`, `cl_message_friend`, `cl_message_friend_color`, `cl_message_highlight_color`, `cl_message_system_color`, `cl_message_team_color`, `cl_nameplates`, `cl_nameplates_clan`, `cl_nameplates_clan_size`, `cl_nameplates_friendmark`, `cl_nameplates_ids`, `cl_nameplates_ids_seperate_line`, `cl_nameplates_ids_size`, `cl_nameplates_offset`, `cl_nameplates_own`, `cl_nameplates_size`, `cl_nameplates_strong`, `cl_nameplates_strong_size`, `cl_nameplates_teamcolors`, `cl_same_clan_color`, `cl_show_chat_friends`, `cl_show_chat_system`, `cl_show_chat_team_members_only`, `cl_show_direction`, `cl_show_finish_messages`, `cl_show_freeze_bars`, `cl_show_hook_coll_other`, `cl_show_hook_coll_own`, `cl_show_ids`, `cl_show_local_time_always`, `cl_show_ninja`, `cl_show_votes_after_voting`, `cl_showchat`, `cl_showhud`, `cl_showhud_ddrace`, `cl_showhud_dummy_actions`, `cl_showhud_healthammo`, `cl_showhud_jumps_indicator`, `cl_showhud_player_angle`, `cl_showhud_player_position`, `cl_showhud_player_speed`, `cl_showhud_score`, `cl_showhud_spectator_count`, `cl_showkillmessages`, `cl_spec_cursor`, `dummy_color_body`, `dummy_color_feet`, `dummy_skin`, `dummy_use_custom_color`, `player_color_body`, `player_color_feet`, `player_skin`, `player_use_custom_color`

**Прочие имена**

`cl_dummy`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [59](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L59) | `DoButton_MenuTab` | — | — |
| [87](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L87) | `DoButton_CheckBoxAutoVMarginAndSet` | Show ingame HUD | `cl_showhud` |
| [90](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L90) | `DoButton_CheckBoxAutoVMarginAndSet` | Show health, shields and ammo | `cl_showhud_healthammo` |
| [91](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L91) | `DoButton_CheckBoxAutoVMarginAndSet` | Show score | `cl_showhud_score` |
| [92](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L92) | `DoButton_CheckBoxAutoVMarginAndSet` | Show local time always | `cl_show_local_time_always` |
| [93](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L93) | `DoButton_CheckBoxAutoVMarginAndSet` | Show spectator cursor | `cl_spec_cursor` |
| [96](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L96) | `DoButton_CheckBoxAutoVMarginAndSet` | Show votes window after voting | `cl_show_votes_after_voting` |
| [106](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L106) | `DoLine_ColorPicker` | Authed name color in scoreboard | `cl_authed_player_color` |
| [107](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L107) | `DoLine_ColorPicker` | Same clan color in scoreboard | `cl_same_clan_color` |
| [115](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L115) | `DoButton_CheckBoxAutoVMarginAndSet` | Show client IDs (scoreboard, chat, spectator) | `cl_show_ids` |
| [116](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L116) | `DoButton_CheckBoxAutoVMarginAndSet` | Show DDRace HUD | `cl_showhud_ddrace` |
| [119](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L119) | `DoButton_CheckBoxAutoVMarginAndSet` | Show jumps indicator | `cl_showhud_jumps_indicator` |
| [127](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L127) | `DoButton_CheckBoxAutoVMarginAndSet` | Show number of spectators | `cl_showhud_spectator_count` |
| [130](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L130) | `DoButton_CheckBoxAutoVMarginAndSet` | Show dummy actions | `cl_showhud_dummy_actions` |
| [133](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L133) | `DoButton_CheckBoxAutoVMarginAndSet` | Show player position | `cl_showhud_player_position` |
| [134](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L134) | `DoButton_CheckBoxAutoVMarginAndSet` | Show player speed | `cl_showhud_player_speed` |
| [135](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L135) | `DoButton_CheckBoxAutoVMarginAndSet` | Show player target angle | `cl_showhud_player_angle` |
| [138](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L138) | `DoButton_CheckBoxAutoVMarginAndSet` | Show freeze bars | `cl_show_freeze_bars` |
| [142](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L142) | `DoScrollbarOption` | Opacity of freeze bars inside freeze | `cl_freezebars_alpha_inside_freeze` |
| [160](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L160) | `DoButton_CheckBox` | Show chat | `cl_showchat` |
| [168](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L168) | `DoButton_CheckBox` | Always show chat | `cl_showchat` |
| [172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L172) | `DoButton_CheckBoxAutoVMarginAndSet` | Show names in chat in team colors | `cl_chat_teamcolors` |
| [173](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L173) | `DoButton_CheckBoxAutoVMarginAndSet` | Show only chat messages from friends | `cl_show_chat_friends` |
| [174](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L174) | `DoButton_CheckBoxAutoVMarginAndSet` | Show only chat messages from team members | `cl_show_chat_team_members_only` |
| [176](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L176) | `DoButton_CheckBoxAutoVMarginAndSet` | Use old chat style | `cl_chat_old` |
| [182](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L182) | `DoScrollbarOption` | Chat font size | `cl_chat_size` |
| [189](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L189) | `DoScrollbarOption` | Chat width | `cl_chat_width` |
| [196](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L196) | `DoLine_ColorPicker` | Chat background color | `cl_chat_background_color` |
| [205](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L205) | `DoLine_ColorPicker` | System message | `cl_message_system_color`, `cl_show_chat_system` |
| [207](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L207) | `DoLine_ColorPicker` | Highlighted message | `cl_message_highlight_color` |
| [209](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L209) | `DoLine_ColorPicker` | Team message | `cl_message_team_color` |
| [211](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L211) | `DoLine_ColorPicker` | Friend message | `cl_message_friend`, `cl_message_friend_color` |
| [213](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L213) | `DoLine_ColorPicker` | Normal message | `cl_message_color` |
| [217](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L217) | `DoLine_ColorPicker` | — | `cl_message_client_color` |
| [517](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L517) | `DoLine_RadioMenu` | Show name plates | — |
| [528](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L528) | `DoScrollbarOption` | Name plates size | `cl_nameplates_size` |
| [530](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L530) | `DoScrollbarOption` | Name plates offset | `cl_nameplates_offset` |
| [532](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L532) | `DoButton_CheckBoxAutoVMarginAndSet` | Show clan above name plates | `cl_nameplates_clan` |
| [535](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L535) | `DoScrollbarOption` | Clan plates size | `cl_nameplates_clan_size` |
| [537](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L537) | `DoButton_CheckBoxAutoVMarginAndSet` | Use team colors for name plates | `cl_nameplates_teamcolors` |
| [538](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L538) | `DoButton_CheckBoxAutoVMarginAndSet` | Show friend icon in name plates | `cl_nameplates_friendmark` |
| [540](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L540) | `DoButton_CheckBoxAutoVMarginAndSet` | Show client IDs in name plates | `cl_nameplates_ids` |
| [542](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L542) | `DoButton_CheckBoxAutoVMarginAndSet` | Show client IDs on a separate line | `cl_nameplates_ids_seperate_line` |
| [547](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L547) | `DoScrollbarOption` | Client IDs size | `cl_nameplates_ids_size` |
| [556](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L556) | `DoButton_CheckBox` | Show hook strength icon indicator | `cl_nameplates_strong` |
| [564](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L564) | `DoButton_CheckBox` | Show hook strength number indicator | `cl_nameplates_strong` |
| [571](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L571) | `DoScrollbarOption` | Size of hook strength icon and number indicator | `cl_nameplates_strong_size` |
| [580](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L580) | `DoLine_RadioMenu` | Show players' key presses | — |
| [588](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L588) | `DoScrollbarOption` | Size of key press icons | `cl_direction_size` |
| [597](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L597) | `DoButton_CheckBox` | Preview player's name plate | `cl_dummy` |
| [617](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L617) | `DoButton_CheckBox` | Show own player's hook collision line | `cl_show_hook_coll_own` |
| [625](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L625) | `DoButton_CheckBox` | Always show own player's hook collision line | `cl_show_hook_coll_own` |
| [630](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L630) | `DoButton_CheckBox` | Show other players' hook collision lines | `cl_show_hook_coll_other` |
| [638](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L638) | `DoButton_CheckBox` | Always show other players' hook collision lines | `cl_show_hook_coll_other` |
| [643](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L643) | `DoScrollbarOption` | Width of your own hook collision line | `cl_hook_coll_size` |
| [646](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L646) | `DoScrollbarOption` | Width of others' hook collision line | `cl_hook_coll_size_other` |
| [649](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L649) | `DoScrollbarOption` | Hook collision line opacity | `cl_hook_coll_alpha` |
| [657](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L657) | `DoButtonLogic` | — | — |
| [659](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L659) | `DoLine_ColorPicker` | When nothing is hookable | `cl_hook_coll_color_no_coll` |
| [660](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L660) | `DoLine_ColorPicker` | When something is hookable | `cl_hook_coll_color_hookable_coll` |
| [661](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L661) | `DoLine_ColorPicker` | When a Tee is hookable | `cl_hook_coll_color_tee_coll` |
| [662](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L662) | `DoLine_ColorPicker` | Hook collision line tip | `cl_hook_coll_tip_color` |
| [794](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L794) | `DoButton_CheckBox` | Preview 'Hook collisions' being pressed | — |
| [808](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L808) | `DoButton_CheckBox` | Show kill messages | `cl_showkillmessages` |
| [814](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L814) | `DoButton_CheckBox` | Show finish messages | `cl_show_finish_messages` |
| [820](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L820) | `DoLine_ColorPicker` | Normal Color | `cl_kill_message_normal_color` |
| [821](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L821) | `DoLine_ColorPicker` | Highlight Color | `cl_kill_message_highlight_color` |
| [835](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L835) | `DoLine_ColorPicker` | Rifle Laser Outline Color | `cl_laser_rifle_outline_color` |
| [836](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L836) | `DoLine_ColorPicker` | Rifle Laser Inner Color | `cl_laser_rifle_inner_color` |
| [837](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L837) | `DoLine_ColorPicker` | Shotgun Laser Outline Color | `cl_laser_sg_outline_color` |
| [838](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L838) | `DoLine_ColorPicker` | Shotgun Laser Inner Color | `cl_laser_sg_inner_color` |
| [849](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L849) | `DoLine_ColorPicker` | Door Laser Outline Color | `cl_laser_door_outline_color` |
| [850](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L850) | `DoLine_ColorPicker` | Door Laser Inner Color | `cl_laser_door_inner_color` |
| [851](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L851) | `DoLine_ColorPicker` | Freeze Laser Outline Color | `cl_laser_freeze_outline_color` |
| [852](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L852) | `DoLine_ColorPicker` | Freeze Laser Inner Color | `cl_laser_freeze_inner_color` |
| [853](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L853) | `DoLine_ColorPicker` | Dragger Outline Color | `cl_laser_dragger_outline_color` |
| [854](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L854) | `DoLine_ColorPicker` | Dragger Inner Color | `cl_laser_dragger_inner_color` |
| [860](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L860) | `DoButton_Menu` | Set all to Rifle | — |
| [875](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_appearance.cpp#L875) | `DoButton_Menu` | Reset to defaults | — |

## menus_settings_assets

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp)

**Имена с совпадением**

`cl_asset_emoticons`, `cl_asset_extras`, `cl_asset_game`, `cl_asset_hud`, `cl_asset_particles`, `cl_assets_entities`

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [374](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp#L374) | `DoButton_MenuTab` | — | — |
| [611](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp#L611) | `DoEditBox_Search` | — | — |
| [621](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp#L621) | `DoButton_Menu` | Assets directory | — |
| [647](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_assets.cpp#L647) | `DoButton_Menu` | — | — |

## menus_settings_controls

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp)

**Имена с совпадением**

`inp_controller_absolute`, `inp_controller_enable`, `inp_controller_sens`, `inp_controller_tolerance`, `inp_controller_x`, `inp_controller_y`, `inp_mousesens`, `ui_controller_sens`, `ui_mousesens`

**Прочие имена**

`inp_controller_guid`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [133](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L133) | `DoEditBox_Search` | — | — |
| [169](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L169) | `DoButton_Menu` | Reset to defaults | — |
| [403](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L403) | `DoButtonLogic` | — | — |
| [513](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L513) | `DoButtonLogic` | — | — |
| [524](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L524) | `DoKeyReader` | — | — |
| [557](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L557) | `DoButton_FontIcon` | — | — |
| [574](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L574) | `DoScrollbarOption` | Ingame mouse sens. | `inp_mousesens` |
| [580](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L580) | `DoScrollbarOption` | UI mouse sens. | `ui_mousesens` |
| [607](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L607) | `DoButton_CheckBox` | Enable controller | `inp_controller_enable` |
| [640](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L640) | `DoDropDown` | — | — |
| [655](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L655) | `DoLine_RadioMenu` | Ingame controller mode | — |
| [665](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L665) | `DoScrollbarOption` | Ingame controller sens. | `inp_controller_sens` |
| [671](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L671) | `DoScrollbarOption` | UI controller sens. | `ui_controller_sens` |
| [676](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L676) | `DoScrollbarOption` | Controller jitter tolerance | `inp_controller_tolerance` |
| [748](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L748) | `DoButton_CheckBox` | — | `inp_controller_x` |
| [754](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_controls.cpp#L754) | `DoButton_CheckBox` | — | `inp_controller_y` |

## menus_settings_credits

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_credits.cpp)

**Имена с совпадением**

—

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [72](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_credits.cpp#L72) | `DoButtonLogic` | — | — |

## menus_settings_ddnet

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp)

**Имена с совпадением**

`cl_antiping`, `cl_antiping_grenade`, `cl_antiping_players`, `cl_antiping_weapons`, `cl_auto_race_record`, `cl_background_color`, `cl_background_entities_color`, `cl_background_show_tiles_layers`, `cl_default_zoom`, `cl_overlay_entities`, `cl_predict_events`, `cl_prediction_margin`, `cl_race_ghost`, `cl_race_ghost_alpha`, `cl_race_ghost_save_best`, `cl_race_save_ghost`, `cl_race_show_ghost`, `cl_replay_length`, `cl_replays`, `cl_run_on_join`, `cl_show_others`, `cl_show_others_alpha`, `cl_showquads`, `cl_smooth_zoom_time`, `cl_text_entities`, `cl_text_entities_size`

**Прочие имена**

`cl_background_entities`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [47](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L47) | `DoButton_CheckBox` | Save the best demo of each race | `cl_auto_race_record` |
| [53](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L53) | `DoButton_CheckBox` | Enable replays | `cl_replays` |
| [64](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L64) | `DoScrollbarOption` | Default length | `cl_replay_length` |
| [67](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L67) | `DoButton_CheckBox` | Enable ghost | `cl_race_ghost` |
| [77](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L77) | `DoButton_CheckBox` | Show ghost | `cl_race_show_ghost` |
| [81](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L81) | `DoScrollbarOption` | Opacity | `cl_race_ghost_alpha` |
| [84](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L84) | `DoButton_CheckBox` | Save ghost | `cl_race_save_ghost` |
| [92](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L92) | `DoButton_CheckBox` | Only save improvements | `cl_race_ghost_save_best` |
| [108](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L108) | `DoScrollbarOption` | Overlay entities | `cl_overlay_entities` |
| [113](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L113) | `DoButton_CheckBox` | Show text entities | `cl_text_entities` |
| [118](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L118) | `DoScrollbarOption` | Size | `cl_text_entities_size` |
| [125](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L125) | `DoButton_CheckBox` | Show others | `cl_show_others` |
| [128](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L128) | `DoScrollbarOption` | Opacity | `cl_show_others_alpha` |
| [134](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L134) | `DoButton_CheckBox` | Show others (own team only) | `cl_show_others` |
| [140](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L140) | `DoButton_CheckBox` | Show background quads | `cl_showquads` |
| [147](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L147) | `DoScrollbarOption` | Default zoom | `cl_default_zoom` |
| [151](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L151) | `DoScrollbarOption` | Prediction margin | `cl_prediction_margin` |
| [154](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L154) | `DoButton_CheckBox` | Predict events (experimental) | `cl_predict_events` |
| [160](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L160) | `DoButton_CheckBox` | AntiPing | `cl_antiping` |
| [174](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L174) | `DoLine_RadioMenu` | AntiPing: predict other players | — |
| [188](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L188) | `DoButton_CheckBox` | Always predict frozen players | `cl_antiping_players` |
| [196](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L196) | `DoButton_CheckBox` | AntiPing: predict weapons | `cl_antiping_weapons` |
| [202](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L202) | `DoButton_CheckBox` | AntiPing: predict grenade paths | `cl_antiping_grenade` |
| [219](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L219) | `DoLine_ColorPicker` | Regular background color | `cl_background_color` |
| [222](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L222) | `DoLine_ColorPicker` | Entities background color | `cl_background_entities_color` |
| [235](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L235) | `DoEditBox` | — | — |
| [239](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L239) | `DoButton_FontIcon` | — | — |
| [244](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L244) | `DoButton_FontIcon` | — | — |
| [256](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L256) | `DoButton_CheckBox` | Use current map as background | — |
| [266](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L266) | `DoButton_CheckBox` | Show tiles layers from BG map | `cl_background_show_tiles_layers` |
| [277](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L277) | `DoButton_Menu` | New random timeout code | — |
| [289](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L289) | `DoEditBox` | — | — |
| [295](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L295) | `DoButton_Menu` | Unregister protocol and file extensions | — |
| [315](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L315) | `DoButton_Menu` | Update now | — |
| [333](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_ddnet.cpp#L333) | `DoButton_Menu` | Check now | — |

## menus_settings_general

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp)

**Имена с совпадением**

`cl_auto_csv`, `cl_auto_csv_max`, `cl_auto_demo_max`, `cl_auto_demo_record`, `cl_auto_screenshot`, `cl_auto_screenshot_max`, `cl_auto_statboard_screenshot`, `cl_auto_statboard_screenshot_max`, `cl_autoswitch_weapons`, `cl_autoswitch_weapons_out_of_ammo`, `cl_dyncam`, `cl_dyncam_smoothness`, `cl_dyncam_stabilizing`, `cl_menu_map`, `cl_mouse_followfactor`, `cl_refresh_rate`, `cl_skip_start_menu`

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [33](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L33) | `DoButton_CheckBox` | Dynamic Camera | `cl_dyncam` |
| [51](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L51) | `DoButton_CheckBox` | Smooth Dynamic Camera | `cl_dyncam_smoothness` |
| [68](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L68) | `DoButton_CheckBox` | Switch weapon on pickup | `cl_autoswitch_weapons` |
| [74](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L74) | `DoButton_CheckBox` | Switch weapon when out of ammo | `cl_autoswitch_weapons_out_of_ammo` |
| [88](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L88) | `DoButton_CheckBox` | Skip the main menu | `cl_skip_start_menu` |
| [95](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L95) | `DoScrollbarOption` | Update Rate | `cl_refresh_rate` |
| [99](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L99) | `DoButton_CheckBox` | Save power by lowering update rate (higher input latency) | `cl_refresh_rate` |
| [106](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L106) | `DoButton_Menu` | Settings file | — |
| [117](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L117) | `DoButton_Menu` | Saves file | — |
| [128](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L128) | `DoButton_Menu` | Config directory | — |
| [139](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L139) | `DoButton_Menu` | Themes directory | — |
| [154](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L154) | `DoButton_CheckBox` | Automatically record demos | `cl_auto_demo_record` |
| [159](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L159) | `DoScrollbarOption` | Max demos | `cl_auto_demo_max` |
| [163](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L163) | `DoButton_CheckBox` | Automatically take game over screenshot | `cl_auto_screenshot` |
| [168](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L168) | `DoScrollbarOption` | Max Screenshots | `cl_auto_screenshot_max` |
| [175](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L175) | `DoButton_CheckBox` | Automatically take statboard screenshot | `cl_auto_statboard_screenshot` |
| [182](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L182) | `DoScrollbarOption` | Max Screenshots | `cl_auto_statboard_screenshot_max` |
| [189](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L189) | `DoButton_CheckBox` | Automatically create statboard csv | `cl_auto_csv` |
| [196](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_general.cpp#L196) | `DoScrollbarOption` | Max CSVs | `cl_auto_csv_max` |

## menus_settings_graphics

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp)

**Имена с совпадением**

`cl_showfps`, `gfx_borderless`, `gfx_display_all_video_modes`, `gfx_fsaa_samples`, `gfx_fullscreen`, `gfx_high_detail`, `gfx_refresh_rate`, `gfx_screen`, `gfx_vsync`

**Прочие имена**

`gfx_backend`, `gfx_driver_is_blocked`, `gfx_gl_major`, `gfx_gl_minor`, `gfx_gl_patch`, `gfx_gpu_name`, `gfx_screen_height`, `gfx_screen_refresh_rate`, `gfx_screen_width`, `ui_color`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [121](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L121) | `DoDropDown` | — | — |
| [158](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L158) | `DoDropDown` | — | `gfx_screen` |
| [166](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L166) | `DoButton_CheckBox` | — | `gfx_vsync` |
| [174](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L174) | `DoButton_CheckBox_Number` | — | `gfx_fsaa_samples` |
| [212](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L212) | `DoButton_CheckBox` | High Detail | `gfx_high_detail` |
| [217](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L217) | `DoButton_CheckBox` | Show FPS | `cl_showfps` |
| [224](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L224) | `DoScrollbarOption` | Refresh Rate | `gfx_refresh_rate` |
| [228](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L228) | `DoLine_ColorPicker` | UI Color | `ui_color` |
| [334](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L334) | `DoDropDown` | — | — |
| [394](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_graphics.cpp#L394) | `DoDropDown` | — | — |

## menus_settings_language

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_language.cpp)

**Имена с совпадением**

—

**Прочие имена**

`cl_languagefile`

## menus_settings_player

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp)

**Имена с совпадением**

`dummy_clan`, `dummy_country`, `dummy_name`, `player_clan`, `player_country`, `player_name`

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [28](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L28) | `DoButton_MenuTab` | Player | — |
| [34](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L34) | `DoButton_MenuTab` | Dummy | — |
| [75](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L75) | `DoEditBox` | — | — |
| [87](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L87) | `DoEditBox` | — | — |
| [178](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L178) | `DoButton_Menu` | Reset filter | — |
| [184](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_player.cpp#L184) | `DoEditBox_Search` | — | — |

## menus_settings_sound

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp)

**Имена с совпадением**

`snd_ambient_volume`, `snd_background_music_volume`, `snd_chat`, `snd_chat_volume`, `snd_enable`, `snd_enable_music`, `snd_game`, `snd_game_volume`, `snd_gun`, `snd_highlight`, `snd_long_pain`, `snd_nonactive_mute`, `snd_servermessage`, `snd_team_chat`, `snd_volume`

**Прочие имена**

—

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [14](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L14) | `DoButton_CheckBox` | Use sounds | `snd_enable` |
| [26](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L26) | `DoButton_CheckBox` | Play background music | `snd_enable_music` |
| [33](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L33) | `DoButton_CheckBox` | Mute when not active | `snd_nonactive_mute` |
| [37](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L37) | `DoButton_CheckBox` | Enable game sounds | `snd_game` |
| [41](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L41) | `DoButton_CheckBox` | Enable gun sound | `snd_gun` |
| [45](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L45) | `DoButton_CheckBox` | Enable long pain sound (used when shooting in freeze) | `snd_long_pain` |
| [49](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L49) | `DoButton_CheckBox` | Enable server message sound | `snd_servermessage` |
| [53](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L53) | `DoButton_CheckBox` | Enable regular chat sound | `snd_chat` |
| [57](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L57) | `DoButton_CheckBox` | Enable team chat sound | `snd_team_chat` |
| [61](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L61) | `DoButton_CheckBox` | Enable highlighted chat sound | `snd_highlight` |
| [68](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L68) | `DoScrollbarOption` | Sound volume | `snd_volume` |
| [75](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L75) | `DoScrollbarOption` | Game sound volume | `snd_game_volume` |
| [82](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L82) | `DoScrollbarOption` | Chat sound volume | `snd_chat_volume` |
| [89](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L89) | `DoScrollbarOption` | Map sound volume | `snd_ambient_volume` |
| [96](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_sound.cpp#L96) | `DoScrollbarOption` | Background music volume | `snd_background_music_volume` |

## menus_settings_tee

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp)

**Имена с совпадением**

`cl_download_community_skins`, `cl_download_skins`, `cl_fat_skins`, `cl_vanilla_skins_only`, `dummy_color_body`, `dummy_color_feet`, `dummy_default_eyes`, `dummy_skin`, `dummy_use_custom_color`, `player_color_body`, `player_color_feet`, `player_default_eyes`, `player_skin`, `player_use_custom_color`

**Прочие имена**

`cl_dummy`, `cl_skin_filter_string`, `cl_skin_prefix`, `debug`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [35](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L35) | `DoButton_MenuTab` | Player | — |
| [42](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L42) | `DoButton_MenuTab` | Dummy | — |
| [117](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L117) | `DoButton_CheckBox` | Download skins | `cl_download_skins` |
| [124](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L124) | `DoButton_CheckBox` | Download community skins | `cl_download_community_skins` |
| [131](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L131) | `DoButton_CheckBox` | Vanilla skins only | `cl_vanilla_skins_only` |
| [138](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L138) | `DoButton_CheckBox` | Fat skins (DDFat) | `cl_fat_skins` |
| [150](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L150) | `DoClearableEditBox` | — | — |
| [163](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L163) | `DoButton_Menu` | — | — |
| [239](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L239) | `DoButtonLogic` | — | — |
| [263](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L263) | `DoClearableEditBox` | — | — |
| [276](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L276) | `DoButton_Menu` | — | — |
| [288](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L288) | `DoButton_CheckBox` | Custom colors | — |
| [315](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L315) | `DoButton_Menu` | — | — |
| [425](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L425) | `DoButton_Favorite` | — | — |
| [459](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L459) | `DoButton_Menu` | Reset filter | — |
| [466](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L466) | `DoEditBox_Search` | — | — |
| [472](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L472) | `DoButton_Menu` | Skin Database | — |
| [478](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L478) | `DoButton_Menu` | Skins directory | — |
| [489](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee.cpp#L489) | `DoButton_Menu` | — | — |

## menus_settings_tee7

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp)

**Имена с совпадением**

—

**Прочие имена**

`cl_dummy`, `cl_skin_filter_string`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [55](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L55) | `DoButton_MenuTab` | Player | — |
| [61](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L61) | `DoButton_MenuTab` | Dummy | — |
| [70](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L70) | `DoButton_MenuTab` | Basic | — |
| [76](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L76) | `DoButton_MenuTab` | Custom | — |
| [129](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L129) | `DoButtonLogic` | — | — |
| [173](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L173) | `DoButton_Menu` | Save | — |
| [183](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L183) | `DoButton_Menu` | Delete | — |
| [191](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L191) | `DoEditBox_Search` | — | — |
| [198](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L198) | `DoButton_Menu` | Skins directory | — |
| [209](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L209) | `DoButton_Menu` | — | — |
| [255](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L255) | `DoButton_MenuTab` | — | — |
| [264](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L264) | `DoButton_CheckBox` | Custom colors | — |
| [288](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_settings_tee7.cpp#L288) | `DoButton_Menu` | — | — |

## menus_start

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp)

**Имена с совпадением**

`cl_confirm_quit_time`, `cl_show_start_menu_images`

**Прочие имена**

`cl_editor`, `ui_page`, `ui_unread_news`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [48](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L48) | `DoButton_Menu` | Discord | — |
| [56](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L56) | `DoButton_Menu` | Learn | — |
| [64](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L64) | `DoButton_Menu` | Tutorial | — |
| [72](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L72) | `DoButton_Menu` | Website | — |
| [80](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L80) | `DoButton_Menu` | News | `ui_unread_news` |
| [90](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L90) | `DoButton_Menu` | Quit | — |
| [105](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L105) | `DoButton_Menu` | Settings | `cl_show_start_menu_images` |
| [120](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L120) | `DoButton_Menu` | Join | — |
| [125](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L125) | `DoButton_Menu` | Stop server | — |
| [130](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L130) | `DoButton_Menu` | Run server | — |
| [138](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L138) | `DoButton_Menu` | Editor | `cl_show_start_menu_images` |
| [147](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L147) | `DoButton_Menu` | Demos | `cl_show_start_menu_images` |
| [155](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L155) | `DoButton_Menu` | Play | `cl_show_start_menu_images` |
| [172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L172) | `DoButton_Menu` | — | — |
| [194](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L194) | `DoButton_Menu` | Update now | — |
| [202](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L202) | `DoButton_Menu` | Restart | — |
| [247](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/menus_start.cpp#L247) | `DoButton_Menu` | Download | — |

## scoreboard

[Исходник](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp)

**Имена с совпадением**

`cl_authed_player_color`, `cl_enable_ping_color`, `cl_same_clan_color`, `cl_scoreboard_on_death`, `cl_show_ids`

**Прочие имена**

`cl_dummy`

| Строка | Элемент | Подпись | Имена в строке |
| ---: | --- | --- | --- |
| [194](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L194) | `DoButtonLogic` | — | — |
| [446](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L446) | `DoButtonLogic` | — | — |
| [450](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L450) | `DoButtonLogic` | — | — |
| [725](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L725) | `DoButtonLogic` | — | — |
| [1300](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L1300) | `DoButton_FontIcon` | — | — |
| [1317](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L1317) | `DoButton_FontIcon` | — | — |
| [1327](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L1327) | `DoButton_FontIcon` | — | — |
| [1341](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L1341) | `DoButton_PopupMenu` | Spectate | — |
