# Сверка имён консольных команд и настроек

Исходная ревизия DDNet `81a2cb137`. В таблицы входят однострочные регистрации `Register` с буквальным именем и макросы `MACRO_CONFIG_*` с флагом `CFGFLAG_CLIENT` в engine/client, engine/shared, game/client и game/editor. Условные блоки препроцессора не вычисляются. Динамические имена и многострочные регистрации могут отсутствовать.

Метка F1 означает совпадение имени в подсказках локальной консоли. Метка bind означает совпадение первого слова действия в подсказках для привязок. Прочерк означает, что такого имени нет в этих подсказках. Это инвентаризация для поиска пробелов. Совпадение имени не проверяет аргументы, поведение, доступность через меню или совместимость файлов. Эти числа не входят в оценку процента переноса.

Для обновления из каталога `rust-client` выполните `RIVIVE_UPDATE_INTERFACES=1 cargo test --locked --release --bin rivive original_console_inventory -- --ignored`. Без переменной тест сверяет документ с исходниками.

## Команды

Найдено уникальных имён в оригинале — 113. Из них встречаются в подсказках Rivive — 113. Требуют сопоставления по поведению или переноса — 0.

| Имя в DDNet | Подсказка Rivive | Регистрация в DDNet |
| --- | --- | --- |
| `+emote` | bind | [emoticon.cpp#L42](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/emoticon.cpp#L42) |
| `+fire` | bind | [controls.cpp#L147](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L147) |
| `+hook` | bind | [controls.cpp#L143](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L143) |
| `+jump` | bind | [controls.cpp#L139](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L139) |
| `+left` | bind | [controls.cpp#L131](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L131) |
| `+nextweapon` | bind | [controls.cpp#L177](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L177) |
| `+prevweapon` | bind | [controls.cpp#L181](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L181) |
| `+right` | bind | [controls.cpp#L135](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L135) |
| `+scoreboard` | bind | [scoreboard.cpp#L112](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L112) |
| `+show_chat` | bind | [chat.cpp#L257](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L257) |
| `+showhookcoll` | bind | [controls.cpp#L151](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L151) |
| `+spectate` | bind | [spectator.cpp#L161](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L161) |
| `+statboard` | bind | [statboard.cpp#L46](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/statboard.cpp#L46) |
| `+toggle` | bind | [config.cpp#L350](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config.cpp#L350) |
| `+weapon1` | bind | [controls.cpp#L156](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L156) |
| `+weapon2` | bind | [controls.cpp#L160](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L160) |
| `+weapon3` | bind | [controls.cpp#L164](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L164) |
| `+weapon4` | bind | [controls.cpp#L168](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L168) |
| `+weapon5` | bind | [controls.cpp#L172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L172) |
| `add_demomarker` | F1 | [client.cpp#L4710](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4710) |
| `add_excluded_community` | F1 | [serverbrowser.cpp#L120](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L120) |
| `add_excluded_country` | F1 | [serverbrowser.cpp#L122](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L122) |
| `add_excluded_type` | F1 | [serverbrowser.cpp#L124](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L124) |
| `add_favorite` | F1 | [client.cpp#L4713](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4713) |
| `add_favorite_community` | F1 | [serverbrowser.cpp#L118](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L118) |
| `add_favorite_skin` | F1 | [skins.cpp#L491](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/skins.cpp#L491) |
| `add_foe` | F1 | [friends.cpp#L52](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L52) |
| `add_friend` | F1 | [friends.cpp#L58](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L58) |
| `begin_favorite_group` | F1 | [client.cpp#L4711](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4711) |
| `benchmark_quit` | F1 | [client.cpp#L4721](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4721) |
| `bind` | F1 | [binds.cpp#L320](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/binds.cpp#L320) |
| `binds` | F1 | [binds.cpp#L321](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/binds.cpp#L321) |
| `callvote` | F1 | [voting.cpp#L246](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/voting.cpp#L246) |
| `chat` | F1, bind | [chat.cpp#L256](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L256) |
| `clear_chat` | F1, bind | [chat.cpp#L260](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L260) |
| `clear_local_console` | F1 | [console.cpp#L1820](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1820) |
| `clear_remote_console` | F1 | [console.cpp#L1821](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1821) |
| `connect` | F1 | [client.cpp#L4693](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4693) |
| `console_page_bottom` | F1 | [console.cpp#L1828](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1828) |
| `console_page_down` | F1 | [console.cpp#L1826](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1826) |
| `console_page_top` | F1 | [console.cpp#L1827](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1827) |
| `console_page_up` | F1 | [console.cpp#L1825](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1825) |
| `dbg_lognetwork` | F1 | [engine.cpp#L103](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/engine.cpp#L103) |
| `demo_play` | F1 | [client.cpp#L4717](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4717) |
| `demo_slice_end` | F1 | [client.cpp#L4716](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4716) |
| `demo_slice_start` | F1 | [client.cpp#L4715](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4715) |
| `demo_speed` | F1 | [client.cpp#L4718](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4718) |
| `disconnect` | F1 | [client.cpp#L4694](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4694) |
| `dummy_connect` | F1, bind | [client.cpp#L4685](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4685) |
| `dummy_disconnect` | F1, bind | [client.cpp#L4686](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4686) |
| `dummy_reset` | F1, bind | [client.cpp#L4687](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4687) |
| `dump_local_console` | F1 | [console.cpp#L1822](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1822) |
| `dump_remote_console` | F1 | [console.cpp#L1823](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1823) |
| `echo` | F1, bind | [chat.cpp#L258](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L258) |
| `echo_config` | F1 | [chat.cpp#L259](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L259) |
| `emote` | F1, bind | [emoticon.cpp#L43](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/emoticon.cpp#L43) |
| `end_favorite_group` | F1 | [client.cpp#L4712](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4712) |
| `exec` | F1 | [console.cpp#L907](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/console.cpp#L907) |
| `exit` | F1 | [client.cpp#L4690](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4690) |
| `foes` | F1 | [friends.cpp#L54](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L54) |
| `friends` | F1 | [friends.cpp#L60](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L60) |
| `goto_switch` | F1 | [camera.cpp#L416](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L416) |
| `goto_tele` | F1 | [camera.cpp#L417](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L417) |
| `gplay` | F1 | [ghost.cpp#L654](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/ghost.cpp#L654) |
| `kill` | F1, bind | [gameclient.cpp#L195](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/gameclient.cpp#L195) |
| `leak_ip_address_to_all_servers` | F1 | [serverbrowser.cpp#L126](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L126) |
| `minimize` | F1 | [client.cpp#L4692](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4692) |
| `net_reset` | F1 | [client.cpp#L4697](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4697) |
| `ping` | F1 | [client.cpp#L4695](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4695) |
| `play` | F1 | [client.cpp#L4707](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4707) |
| `quit` | F1 | [client.cpp#L4689](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4689) |
| `rcon` | F1 | [client.cpp#L4704](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4704) |
| `rcon_auth` | F1 | [client.cpp#L4705](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4705) |
| `rcon_login` | F1 | [client.cpp#L4706](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4706) |
| `ready_change` | F1, bind | [gameclient.cpp#L196](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/gameclient.cpp#L196) |
| `record` | F1 | [client.cpp#L4708](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4708) |
| `remove_excluded_community` | F1 | [serverbrowser.cpp#L121](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L121) |
| `remove_excluded_country` | F1 | [serverbrowser.cpp#L123](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L123) |
| `remove_excluded_type` | F1 | [serverbrowser.cpp#L125](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L125) |
| `remove_favorite` | F1 | [client.cpp#L4714](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4714) |
| `remove_favorite_community` | F1 | [serverbrowser.cpp#L119](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/serverbrowser.cpp#L119) |
| `remove_favorite_skin` | F1 | [skins.cpp#L492](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/skins.cpp#L492) |
| `remove_foe` | F1 | [friends.cpp#L53](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L53) |
| `remove_friend` | F1 | [friends.cpp#L59](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/friends.cpp#L59) |
| `reset` | F1 | [config.cpp#L348](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config.cpp#L348) |
| `restart` | F1 | [client.cpp#L4691](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4691) |
| `save_replay` | F1, bind | [client.cpp#L4720](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4720) |
| `say` | F1, bind | [chat.cpp#L254](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L254) |
| `say_team` | F1, bind | [chat.cpp#L255](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/chat.cpp#L255) |
| `screenshot` | F1, bind | [client.cpp#L4696](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4696) |
| `set_view` | F1 | [camera.cpp#L414](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L414) |
| `set_view_relative` | F1 | [camera.cpp#L415](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L415) |
| `spectate` | F1, bind | [spectator.cpp#L162](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L162) |
| `spectate_closest` | F1, bind | [spectator.cpp#L165](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L165) |
| `spectate_multiview` | F1, bind | [spectator.cpp#L166](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L166) |
| `spectate_next` | F1, bind | [spectator.cpp#L163](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L163) |
| `spectate_previous` | F1, bind | [spectator.cpp#L164](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/spectator.cpp#L164) |
| `start_video` | F1 | [client.cpp#L4700](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4700) |
| `stop_video` | F1 | [client.cpp#L4701](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4701) |
| `stoprecord` | F1 | [client.cpp#L4709](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/client/client.cpp#L4709) |
| `team` | F1, bind | [gameclient.cpp#L194](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/gameclient.cpp#L194) |
| `toggle` | F1, bind | [config.cpp#L349](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config.cpp#L349) |
| `toggle_local_console` | F1 | [console.cpp#L1818](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1818) |
| `toggle_remote_console` | F1 | [console.cpp#L1819](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/console.cpp#L1819) |
| `toggle_scoreboard_cursor` | bind | [scoreboard.cpp#L113](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/scoreboard.cpp#L113) |
| `tp_dummy_to_cursor` | F1, bind | [controls.cpp#L185](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L185) |
| `tp_to_cursor` | F1, bind | [controls.cpp#L184](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/controls.cpp#L184) |
| `unbind` | F1 | [binds.cpp#L322](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/binds.cpp#L322) |
| `unbindall` | F1 | [binds.cpp#L323](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/binds.cpp#L323) |
| `vote` | F1, bind | [voting.cpp#L247](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/voting.cpp#L247) |
| `zoom` | F1, bind | [camera.cpp#L413](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L413) |
| `zoom+` | F1, bind | [camera.cpp#L411](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L411) |
| `zoom-` | F1, bind | [camera.cpp#L412](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/game/client/components/camera.cpp#L412) |

## Настройки

Найдено уникальных имён в оригинале — 423. Из них встречаются в подсказках Rivive — 385. Требуют сопоставления по поведению или переноса — 38.

| Имя в DDNet | Подсказка Rivive | Регистрация в DDNet |
| --- | --- | --- |
| `bindaddr` | F1 | [config_variables.h#L462](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L462) |
| `br_cached_best_serverinfo_url` | F1 | [config_variables.h#L384](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L384) |
| `br_demo_fetch_info` | F1 | [config_variables.h#L392](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L392) |
| `br_demo_sort` | F1 | [config_variables.h#L390](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L390) |
| `br_demo_sort_order` | F1 | [config_variables.h#L391](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L391) |
| `br_exclude_string` | F1 | [config_variables.h#L367](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L367) |
| `br_filter_connecting_players` | F1 | [config_variables.h#L377](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L377) |
| `br_filter_country` | F1 | [config_variables.h#L372](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L372) |
| `br_filter_country_index` | F1 | [config_variables.h#L373](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L373) |
| `br_filter_empty` | F1 | [config_variables.h#L369](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L369) |
| `br_filter_friends` | F1 | [config_variables.h#L371](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L371) |
| `br_filter_full` | F1 | [config_variables.h#L368](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L368) |
| `br_filter_gametype` | F1 | [config_variables.h#L375](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L375) |
| `br_filter_gametype_strict` | F1 | [config_variables.h#L376](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L376) |
| `br_filter_login` | F1 | [config_variables.h#L380](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L380) |
| `br_filter_pw` | F1 | [config_variables.h#L374](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L374) |
| `br_filter_serveraddress` | F1 | [config_variables.h#L378](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L378) |
| `br_filter_spectators` | F1 | [config_variables.h#L370](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L370) |
| `br_filter_string` | F1 | [config_variables.h#L366](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L366) |
| `br_filter_unfinished_map` | F1 | [config_variables.h#L379](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L379) |
| `br_indicate_finished` | F1 | [config_variables.h#L382](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L382) |
| `br_location` | F1 | [config_variables.h#L383](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L383) |
| `br_max_requests` | F1 | [config_variables.h#L388](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L388) |
| `br_sort` | F1 | [config_variables.h#L386](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L386) |
| `br_sort_order` | F1 | [config_variables.h#L387](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L387) |
| `cl_afk_emote` | F1, bind | [config_variables.h#L59](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L59) |
| `cl_airjumpindicator` | F1, bind | [config_variables.h#L107](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L107) |
| `cl_antiping` | F1, bind | [config_variables.h#L20](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L20) |
| `cl_antiping_grenade` | F1, bind | [config_variables.h#L22](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L22) |
| `cl_antiping_gunfire` | F1, bind | [config_variables.h#L25](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L25) |
| `cl_antiping_limit` | F1, bind | [config_variables.h#L18](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L18) |
| `cl_antiping_percent` | F1, bind | [config_variables.h#L19](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L19) |
| `cl_antiping_players` | F1, bind | [config_variables.h#L21](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L21) |
| `cl_antiping_preinput` | F1, bind | [config_variables.h#L26](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L26) |
| `cl_antiping_smooth` | F1, bind | [config_variables.h#L24](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L24) |
| `cl_antiping_weapons` | F1, bind | [config_variables.h#L23](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L23) |
| `cl_asset_emoticons` | F1 | [config_variables.h#L361](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L361) |
| `cl_asset_extras` | F1 | [config_variables.h#L364](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L364) |
| `cl_asset_game` | F1 | [config_variables.h#L360](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L360) |
| `cl_asset_hud` | F1 | [config_variables.h#L363](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L363) |
| `cl_asset_particles` | F1 | [config_variables.h#L362](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L362) |
| `cl_assets_entities` | F1 | [config_variables.h#L359](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L359) |
| `cl_authed_player_color` | F1, bind | [config_variables.h#L65](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L65) |
| `cl_auto_csv` | F1 | [config_variables.h#L352](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L352) |
| `cl_auto_csv_max` | F1 | [config_variables.h#L353](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L353) |
| `cl_auto_demo_max` | F1 | [config_variables.h#L349](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L349) |
| `cl_auto_demo_on_connect` | F1 | [config_variables.h#L348](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L348) |
| `cl_auto_demo_record` | F1 | [config_variables.h#L347](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L347) |
| `cl_auto_race_record` | F1 | [config_variables.h#L659](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L659) |
| `cl_auto_screenshot` | F1 | [config_variables.h#L350](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L350) |
| `cl_auto_screenshot_max` | F1 | [config_variables.h#L351](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L351) |
| `cl_auto_statboard_screenshot` | F1 | [config_variables.h#L168](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L168) |
| `cl_auto_statboard_screenshot_max` | F1 | [config_variables.h#L169](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L169) |
| `cl_autoswitch_weapons` | F1, bind | [config_variables.h#L69](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L69) |
| `cl_autoswitch_weapons_out_of_ammo` | F1, bind | [config_variables.h#L70](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L70) |
| `cl_back_button` | F1, bind | [config_variables.h#L36](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L36), [config_variables.h#L38](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L38) |
| `cl_back_button_x` | F1, bind | [config_variables.h#L40](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L40) |
| `cl_back_button_y` | F1, bind | [config_variables.h#L41](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L41) |
| `cl_background_color` | F1, bind | [config_variables.h#L677](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L677) |
| `cl_background_entities` | F1 | [config_variables.h#L679](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L679) |
| `cl_background_entities_color` | F1, bind | [config_variables.h#L678](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L678) |
| `cl_background_show_tiles_layers` | F1, bind | [config_variables.h#L688](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L688) |
| `cl_camera_speed` | F1, bind | [config_variables.h#L686](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L686) |
| `cl_chat_background_color` | F1 | [config_variables.h#L752](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L752) |
| `cl_chat_old` | F1, bind | [config_variables.h#L749](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L749) |
| `cl_chat_reset` | F1, bind | [config_variables.h#L748](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L748) |
| `cl_chat_size` | F1, bind | [config_variables.h#L750](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L750) |
| `cl_chat_teamcolors` | F1, bind | [config_variables.h#L747](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L747) |
| `cl_chat_width` | F1, bind | [config_variables.h#L751](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L751) |
| `cl_config_version` | — | [config_variables.h#L761](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L761) |
| `cl_confirm_disconnect_time` | F1, bind | [config_variables.h#L757](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L757) |
| `cl_confirm_quit_time` | F1, bind | [config_variables.h#L758](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L758) |
| `cl_contact_port` | F1, bind | [config_variables.h#L459](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L459) |
| `cl_default_zoom` | F1, bind | [config_variables.h#L171](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L171) |
| `cl_demo_keyboard_shortcuts` | F1, bind | [config_variables.h#L768](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L768) |
| `cl_demo_name` | F1 | [config_variables.h#L663](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L663) |
| `cl_demo_show_pause` | F1, bind | [config_variables.h#L767](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L767) |
| `cl_demo_show_speed` | F1, bind | [config_variables.h#L766](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L766) |
| `cl_demo_slice_begin` | F1 | [config_variables.h#L764](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L764) |
| `cl_demo_slice_end` | F1 | [config_variables.h#L765](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L765) |
| `cl_direction_size` | F1, bind | [config_variables.h#L755](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L755) |
| `cl_download_community_skins` | F1 | [config_variables.h#L166](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L166) |
| `cl_download_skins` | F1 | [config_variables.h#L165](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L165) |
| `cl_dummy` | F1, bind | [config_variables.h#L256](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L256) |
| `cl_dummy_control` | F1, bind | [config_variables.h#L263](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L263) |
| `cl_dummy_copy_moves` | F1, bind | [config_variables.h#L260](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L260) |
| `cl_dummy_fire` | F1, bind | [config_variables.h#L265](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L265) |
| `cl_dummy_hammer` | F1, bind | [config_variables.h#L257](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L257) |
| `cl_dummy_hook` | F1, bind | [config_variables.h#L266](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L266) |
| `cl_dummy_jump` | F1, bind | [config_variables.h#L264](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L264) |
| `cl_dummy_port` | F1, bind | [config_variables.h#L458](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L458) |
| `cl_dummy_resetonswitch` | F1, bind | [config_variables.h#L258](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L258) |
| `cl_dummy_restore_weapon` | F1, bind | [config_variables.h#L259](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L259) |
| `cl_dyncam` | F1, bind | [config_variables.h#L117](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L117) |
| `cl_dyncam_deadzone` | F1, bind | [config_variables.h#L121](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L121) |
| `cl_dyncam_follow_factor` | F1, bind | [config_variables.h#L122](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L122) |
| `cl_dyncam_max_distance` | F1, bind | [config_variables.h#L118](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L118) |
| `cl_dyncam_min_distance` | F1, bind | [config_variables.h#L119](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L119) |
| `cl_dyncam_mousesens` | F1, bind | [config_variables.h#L120](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L120) |
| `cl_dyncam_smoothness` | F1, bind | [config_variables.h#L124](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L124) |
| `cl_dyncam_stabilizing` | F1, bind | [config_variables.h#L125](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L125) |
| `cl_editor` | F1 | [config_variables.h#L343](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L343) |
| `cl_editor_max_history` | F1, bind | [config_variables.h#L345](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L345) |
| `cl_enable_ping_color` | F1, bind | [config_variables.h#L68](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L68) |
| `cl_eye_duration` | F1 | [config_variables.h#L101](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L101) |
| `cl_eye_wheel` | F1, bind | [config_variables.h#L100](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L100) |
| `cl_fat_skins` | F1, bind | [config_variables.h#L181](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L181) |
| `cl_freeze_stars` | F1, bind | [config_variables.h#L102](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L102) |
| `cl_freezebars_alpha_inside_freeze` | F1, bind | [config_variables.h#L86](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L86) |
| `cl_friends_ignore_clan` | F1 | [config_variables.h#L357](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L357) |
| `cl_hook_coll_alpha` | F1, bind | [config_variables.h#L740](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L740) |
| `cl_hook_coll_color_hookable_coll` | F1 | [config_variables.h#L743](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L743) |
| `cl_hook_coll_color_no_coll` | F1 | [config_variables.h#L742](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L742) |
| `cl_hook_coll_color_tee_coll` | F1 | [config_variables.h#L744](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L744) |
| `cl_hook_coll_size` | F1, bind | [config_variables.h#L738](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L738) |
| `cl_hook_coll_size_other` | F1, bind | [config_variables.h#L739](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L739) |
| `cl_hook_coll_tip_color` | F1 | [config_variables.h#L745](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L745) |
| `cl_input_fifo` | — | [config_variables.h#L760](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L760) |
| `cl_kill_message_highlight_color` | F1, bind | [config_variables.h#L649](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L649) |
| `cl_kill_message_normal_color` | F1, bind | [config_variables.h#L648](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L648) |
| `cl_languagefile` | F1 | [config_variables.h#L154](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L154) |
| `cl_laser_door_inner_color` | F1, bind | [config_variables.h#L641](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L641) |
| `cl_laser_door_outline_color` | F1, bind | [config_variables.h#L642](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L642) |
| `cl_laser_dragger_inner_color` | F1, bind | [config_variables.h#L645](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L645) |
| `cl_laser_dragger_outline_color` | F1, bind | [config_variables.h#L646](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L646) |
| `cl_laser_freeze_inner_color` | F1, bind | [config_variables.h#L643](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L643) |
| `cl_laser_freeze_outline_color` | F1, bind | [config_variables.h#L644](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L644) |
| `cl_laser_rifle_inner_color` | F1, bind | [config_variables.h#L637](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L637) |
| `cl_laser_rifle_outline_color` | F1, bind | [config_variables.h#L638](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L638) |
| `cl_laser_sg_inner_color` | F1, bind | [config_variables.h#L639](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L639) |
| `cl_laser_sg_outline_color` | F1, bind | [config_variables.h#L640](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L640) |
| `cl_limit_max_zoom_level` | F1, bind | [config_variables.h#L173](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L173) |
| `cl_map_download_connect_timeout_ms` | F1, bind | [config_variables.h#L150](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L150) |
| `cl_map_download_low_speed_limit` | F1, bind | [config_variables.h#L151](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L151) |
| `cl_map_download_low_speed_time` | F1, bind | [config_variables.h#L152](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L152) |
| `cl_map_download_url` | F1 | [config_variables.h#L149](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L149) |
| `cl_menu_map` | F1 | [config_variables.h#L683](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L683) |
| `cl_message_client_color` | F1, bind | [config_variables.h#L633](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L633) |
| `cl_message_color` | F1, bind | [config_variables.h#L636](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L636) |
| `cl_message_friend` | F1, bind | [config_variables.h#L651](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L651) |
| `cl_message_friend_color` | F1, bind | [config_variables.h#L652](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L652) |
| `cl_message_highlight_color` | F1, bind | [config_variables.h#L634](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L634) |
| `cl_message_system_color` | F1, bind | [config_variables.h#L632](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L632) |
| `cl_message_team_color` | F1, bind | [config_variables.h#L635](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L635) |
| `cl_motd_time` | F1, bind | [config_variables.h#L146](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L146) |
| `cl_mouse_deadzone` | F1, bind | [config_variables.h#L112](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L112) |
| `cl_mouse_followfactor` | F1, bind | [config_variables.h#L113](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L113) |
| `cl_mouse_max_distance` | F1, bind | [config_variables.h#L114](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L114) |
| `cl_mouse_min_distance` | F1, bind | [config_variables.h#L115](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L115) |
| `cl_multiview_sensitivity` | F1, bind | [config_variables.h#L127](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L127) |
| `cl_multiview_zoom_smoothness` | F1, bind | [config_variables.h#L128](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L128) |
| `cl_nameplates` | F1, bind | [config_variables.h#L43](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L43) |
| `cl_nameplates_always` | F1, bind | [config_variables.h#L44](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L44) |
| `cl_nameplates_clan` | F1, bind | [config_variables.h#L47](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L47) |
| `cl_nameplates_clan_size` | F1, bind | [config_variables.h#L48](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L48) |
| `cl_nameplates_friendmark` | F1, bind | [config_variables.h#L55](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L55) |
| `cl_nameplates_ids` | F1, bind | [config_variables.h#L49](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L49) |
| `cl_nameplates_ids_seperate_line` | F1, bind | [config_variables.h#L51](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L51) |
| `cl_nameplates_ids_size` | F1, bind | [config_variables.h#L50](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L50) |
| `cl_nameplates_offset` | F1, bind | [config_variables.h#L52](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L52) |
| `cl_nameplates_own` | F1, bind | [config_variables.h#L54](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L54) |
| `cl_nameplates_size` | F1, bind | [config_variables.h#L46](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L46) |
| `cl_nameplates_strong` | F1, bind | [config_variables.h#L56](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L56) |
| `cl_nameplates_strong_size` | F1, bind | [config_variables.h#L57](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L57) |
| `cl_nameplates_teamcolors` | F1, bind | [config_variables.h#L45](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L45) |
| `cl_old_gun_position` | F1, bind | [config_variables.h#L756](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L756) |
| `cl_overlay_entities` | F1, bind | [config_variables.h#L675](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L675) |
| `cl_port` | F1, bind | [config_variables.h#L457](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L457) |
| `cl_predict` | F1, bind | [config_variables.h#L15](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L15) |
| `cl_predict_dummy` | F1, bind | [config_variables.h#L16](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L16) |
| `cl_predict_events` | F1, bind | [config_variables.h#L17](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L17) |
| `cl_predict_freeze` | F1, bind | [config_variables.h#L734](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L734) |
| `cl_prediction_margin` | F1, bind | [config_variables.h#L27](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L27) |
| `cl_print_broadcasts` | F1, bind | [config_variables.h#L355](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L355) |
| `cl_print_motd` | F1, bind | [config_variables.h#L356](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L356) |
| `cl_race_binds_set` | — | [config_variables.h#L549](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L549) |
| `cl_race_ghost` | F1 | [config_variables.h#L664](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L664) |
| `cl_race_ghost_alpha` | F1 | [config_variables.h#L670](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L670) |
| `cl_race_ghost_save_best` | F1, bind | [config_variables.h#L669](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L669) |
| `cl_race_ghost_server_control` | F1, bind | [config_variables.h#L665](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L665) |
| `cl_race_ghost_strict_map` | F1, bind | [config_variables.h#L668](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L668) |
| `cl_race_record_server_control` | F1 | [config_variables.h#L662](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L662) |
| `cl_race_save_ghost` | F1 | [config_variables.h#L667](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L667) |
| `cl_race_show_ghost` | F1 | [config_variables.h#L666](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L666) |
| `cl_reconnect_full` | F1 | [config_variables.h#L630](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L630) |
| `cl_reconnect_timeout` | F1 | [config_variables.h#L629](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L629) |
| `cl_refresh_rate` | F1, bind | [config_variables.h#L341](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L341) |
| `cl_refresh_rate_inactive` | F1, bind | [config_variables.h#L342](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L342) |
| `cl_replay_length` | F1 | [config_variables.h#L661](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L661) |
| `cl_replays` | F1 | [config_variables.h#L660](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L660) |
| `cl_rotation_radius` | F1, bind | [config_variables.h#L684](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L684) |
| `cl_rotation_speed` | F1, bind | [config_variables.h#L685](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L685) |
| `cl_run_on_join` | F1 | [config_variables.h#L680](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L680) |
| `cl_same_clan_color` | F1, bind | [config_variables.h#L66](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L66) |
| `cl_save_settings` | F1, bind | [config_variables.h#L340](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L340) |
| `cl_scoreboard_on_death` | F1, bind | [config_variables.h#L658](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L658) |
| `cl_show_broadcasts` | F1, bind | [config_variables.h#L354](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L354) |
| `cl_show_chat_friends` | F1, bind | [config_variables.h#L91](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L91) |
| `cl_show_chat_system` | F1, bind | [config_variables.h#L93](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L93) |
| `cl_show_chat_team_members_only` | F1, bind | [config_variables.h#L92](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L92) |
| `cl_show_direction` | F1, bind | [config_variables.h#L754](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L754) |
| `cl_show_finish_messages` | F1, bind | [config_variables.h#L95](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L95) |
| `cl_show_freeze_bars` | F1, bind | [config_variables.h#L85](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L85) |
| `cl_show_hook_coll_other` | F1, bind | [config_variables.h#L736](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L736) |
| `cl_show_hook_coll_own` | F1, bind | [config_variables.h#L737](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L737) |
| `cl_show_ids` | F1, bind | [config_variables.h#L657](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L657) |
| `cl_show_local_time_always` | F1, bind | [config_variables.h#L97](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L97) |
| `cl_show_ninja` | F1, bind | [config_variables.h#L735](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L735) |
| `cl_show_others` | F1, bind | [config_variables.h#L673](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L673) |
| `cl_show_others_alpha` | F1, bind | [config_variables.h#L674](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L674) |
| `cl_show_start_menu_images` | F1, bind | [config_variables.h#L269](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L269) |
| `cl_show_votes_after_voting` | F1, bind | [config_variables.h#L96](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L96) |
| `cl_show_welcome` | — | [config_variables.h#L145](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L145) |
| `cl_showchat` | F1, bind | [config_variables.h#L90](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L90) |
| `cl_showemotes` | F1, bind | [config_variables.h#L89](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L89) |
| `cl_showfps` | F1, bind | [config_variables.h#L98](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L98) |
| `cl_showhud` | F1, bind | [config_variables.h#L72](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L72) |
| `cl_showhud_ddrace` | F1, bind | [config_variables.h#L82](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L82) |
| `cl_showhud_dummy_actions` | F1, bind | [config_variables.h#L78](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L78) |
| `cl_showhud_healthammo` | F1, bind | [config_variables.h#L73](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L73) |
| `cl_showhud_jumps_indicator` | F1, bind | [config_variables.h#L83](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L83) |
| `cl_showhud_player_angle` | F1, bind | [config_variables.h#L81](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L81) |
| `cl_showhud_player_position` | F1, bind | [config_variables.h#L79](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L79) |
| `cl_showhud_player_speed` | F1, bind | [config_variables.h#L80](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L80) |
| `cl_showhud_score` | F1, bind | [config_variables.h#L74](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L74) |
| `cl_showhud_spectator` | F1, bind | [config_variables.h#L84](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L84) |
| `cl_showhud_spectator_count` | F1, bind | [config_variables.h#L77](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L77) |
| `cl_showhud_time_cp_diff` | F1, bind | [config_variables.h#L76](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L76) |
| `cl_showhud_timer` | F1, bind | [config_variables.h#L75](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L75) |
| `cl_showkillmessages` | F1, bind | [config_variables.h#L94](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L94) |
| `cl_shownotifications` | F1, bind | [config_variables.h#L88](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L88) |
| `cl_showpred` | F1, bind | [config_variables.h#L99](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L99) |
| `cl_showquads` | F1, bind | [config_variables.h#L676](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L676) |
| `cl_showrecord` | F1, bind | [config_variables.h#L87](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L87) |
| `cl_skin_community_download_url` | F1 | [config_variables.h#L163](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L163) |
| `cl_skin_download_url` | F1 | [config_variables.h#L162](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L162) |
| `cl_skin_filter_string` | F1 | [config_variables.h#L344](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L344) |
| `cl_skin_prefix` | F1 | [config_variables.h#L180](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L180) |
| `cl_skins_loaded_max` | F1 | [config_variables.h#L158](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L158), [config_variables.h#L160](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L160) |
| `cl_skip_start_menu` | F1, bind | [config_variables.h#L270](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L270) |
| `cl_smooth_spectating_time` | F1, bind | [config_variables.h#L131](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L131) |
| `cl_smooth_zoom_time` | F1, bind | [config_variables.h#L172](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L172) |
| `cl_spec_auto_sync` | F1, bind | [config_variables.h#L105](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L105) |
| `cl_spec_cursor` | F1, bind | [config_variables.h#L104](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L104) |
| `cl_spectator_mouseclicks` | F1, bind | [config_variables.h#L130](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L130) |
| `cl_streamer_mode` | F1, bind | [config_variables.h#L63](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L63) |
| `cl_sub_tick_aiming` | F1, bind | [config_variables.h#L28](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L28) |
| `cl_text_entities` | F1, bind | [config_variables.h#L60](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L60) |
| `cl_text_entities_editor` | F1, bind | [config_variables.h#L62](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L62) |
| `cl_text_entities_size` | F1, bind | [config_variables.h#L61](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L61) |
| `cl_threadsoundloading` | F1, bind | [config_variables.h#L108](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L108) |
| `cl_timeout_seed` | — | [config_variables.h#L759](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L759) |
| `cl_touch_controls` | F1, bind | [config_variables.h#L30](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L30), [config_variables.h#L32](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L32) |
| `cl_unpredicted_shadow` | F1, bind | [config_variables.h#L732](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L732) |
| `cl_unpredicted_shadow_alpha` | F1, bind | [config_variables.h#L733](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L733) |
| `cl_vanilla_skins_only` | F1 | [config_variables.h#L164](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L164) |
| `cl_video_crf` | F1 | [config_variables.h#L317](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L317) |
| `cl_video_pausewithdemo` | F1, bind | [config_variables.h#L310](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L310) |
| `cl_video_preset` | F1 | [config_variables.h#L318](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L318) |
| `cl_video_recorder_fps` | F1 | [config_variables.h#L806](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L806) |
| `cl_video_show_direction` | F1, bind | [config_variables.h#L315](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L315) |
| `cl_video_show_hook_coll_other` | F1, bind | [config_variables.h#L314](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L314) |
| `cl_video_show_important_alerts` | F1, bind | [config_variables.h#L316](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L316) |
| `cl_video_showchat` | F1, bind | [config_variables.h#L312](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L312) |
| `cl_video_showhud` | F1, bind | [config_variables.h#L311](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L311) |
| `cl_video_sound_enable` | F1, bind | [config_variables.h#L313](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L313) |
| `cl_warning_teambalance` | F1, bind | [config_variables.h#L110](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L110) |
| `conn_resend_requests_per_second` | F1, bind | [config_variables.h#L656](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L656) |
| `conn_timeout` | F1, bind | [config_variables.h#L654](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L654) |
| `console_enable_colors` | F1, bind | [config_variables.h#L338](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L338) |
| `console_output_level` | — | [config_variables.h#L337](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L337) |
| `dbg_gfx` | — | [config_variables.h#L527](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L527) |
| `dbg_graphs` | F1, bind | [config_variables.h#L526](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L526) |
| `dbg_http` | — | [config_variables.h#L525](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L525) |
| `dbg_render_cluster_clips` | — | [config_variables.h#L533](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L533) |
| `dbg_render_group_clips` | F1, bind | [config_variables.h#L531](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L531) |
| `dbg_render_quad_clips` | — | [config_variables.h#L532](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L532) |
| `dbg_render_tile_clips` | — | [config_variables.h#L534](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L534) |
| `dbg_tuning` | F1, bind | [config_variables.h#L323](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L323) |
| `dbg_websockets` | — | [config_variables.h#L529](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L529) |
| `debug` | — | [config_variables.h#L523](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L523) |
| `dummy7_color_body` | F1 | [config_variables.h#L204](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L204) |
| `dummy7_color_decoration` | F1 | [config_variables.h#L208](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L208) |
| `dummy7_color_eyes` | F1 | [config_variables.h#L210](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L210) |
| `dummy7_color_feet` | F1 | [config_variables.h#L205](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L205) |
| `dummy7_color_hands` | F1 | [config_variables.h#L209](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L209) |
| `dummy7_color_marking` | F1 | [config_variables.h#L207](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L207) |
| `dummy7_skin` | F1 | [config_variables.h#L217](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L217) |
| `dummy7_skin_body` | F1 | [config_variables.h#L218](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L218) |
| `dummy7_skin_decoration` | F1 | [config_variables.h#L220](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L220) |
| `dummy7_skin_eyes` | F1 | [config_variables.h#L223](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L223) |
| `dummy7_skin_feet` | F1 | [config_variables.h#L222](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L222) |
| `dummy7_skin_hands` | F1 | [config_variables.h#L221](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L221) |
| `dummy7_skin_marking` | F1 | [config_variables.h#L219](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L219) |
| `dummy7_use_custom_color_body` | F1 | [config_variables.h#L211](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L211) |
| `dummy7_use_custom_color_decoration` | F1 | [config_variables.h#L213](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L213) |
| `dummy7_use_custom_color_eyes` | F1 | [config_variables.h#L216](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L216) |
| `dummy7_use_custom_color_feet` | F1 | [config_variables.h#L215](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L215) |
| `dummy7_use_custom_color_hands` | F1 | [config_variables.h#L214](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L214) |
| `dummy7_use_custom_color_marking` | F1 | [config_variables.h#L212](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L212) |
| `dummy_clan` | F1 | [config_variables.h#L249](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L249) |
| `dummy_color_body` | F1 | [config_variables.h#L252](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L252) |
| `dummy_color_feet` | F1 | [config_variables.h#L253](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L253) |
| `dummy_country` | F1 | [config_variables.h#L250](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L250) |
| `dummy_default_eyes` | F1, bind | [config_variables.h#L255](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L255) |
| `dummy_name` | F1 | [config_variables.h#L248](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L248) |
| `dummy_skin` | F1 | [config_variables.h#L254](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L254) |
| `dummy_use_custom_color` | F1 | [config_variables.h#L251](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L251) |
| `ed_align_quads` | — | [config_variables.h#L139](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L139) |
| `ed_auto_map_reload` | — | [config_variables.h#L141](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L141) |
| `ed_autosave_interval` | F1, bind | [config_variables.h#L133](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L133) |
| `ed_autosave_max` | F1, bind | [config_variables.h#L134](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L134) |
| `ed_layer_selector` | F1, bind | [config_variables.h#L142](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L142) |
| `ed_limit_max_zoom_level` | F1, bind | [config_variables.h#L136](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L136) |
| `ed_show_ingame_entities` | F1, bind | [config_variables.h#L143](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L143) |
| `ed_show_quads_rect` | — | [config_variables.h#L140](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L140) |
| `ed_showkeys` | F1, bind | [config_variables.h#L138](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L138) |
| `ed_smooth_zoom_time` | F1, bind | [config_variables.h#L135](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L135) |
| `ed_zoom_target` | F1, bind | [config_variables.h#L137](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L137) |
| `events` | — | [config_variables.h#L330](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L330) |
| `gfx_3d_texture_analysis_ran` | — | [config_variables.h#L788](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L788) |
| `gfx_3d_texture_analysis_renderer` | — | [config_variables.h#L789](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L789) |
| `gfx_3d_texture_analysis_version` | — | [config_variables.h#L790](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L790) |
| `gfx_asyncrender_old` | — | [config_variables.h#L439](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L439) |
| `gfx_backend` | F1 | [config_variables.h#L794](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L794), [config_variables.h#L796](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L796), [config_variables.h#L798](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L798), [config_variables.h#L800](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L800) |
| `gfx_backgroundrender` | F1, bind | [config_variables.h#L437](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L437) |
| `gfx_borderless` | F1, bind | [config_variables.h#L422](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L422), [config_variables.h#L429](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L429) |
| `gfx_display_all_video_modes` | F1, bind | [config_variables.h#L433](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L433) |
| `gfx_driver_is_blocked` | — | [config_variables.h#L804](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L804) |
| `gfx_fsaa_samples` | F1, bind | [config_variables.h#L435](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L435) |
| `gfx_fullscreen` | F1, bind | [config_variables.h#L424](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L424), [config_variables.h#L426](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L426), [config_variables.h#L430](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L430) |
| `gfx_gl_major` | — | [config_variables.h#L772](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L772), [config_variables.h#L774](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L774), [config_variables.h#L776](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L776) |
| `gfx_gl_minor` | — | [config_variables.h#L779](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L779), [config_variables.h#L781](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L781) |
| `gfx_gl_patch` | — | [config_variables.h#L783](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L783) |
| `gfx_gl_texture_lod_bias` | — | [config_variables.h#L786](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L786) |
| `gfx_gpu_name` | F1 | [config_variables.h#L792](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L792) |
| `gfx_high_detail` | F1, bind | [config_variables.h#L434](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L434) |
| `gfx_noclip` | F1, bind | [config_variables.h#L245](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L245) |
| `gfx_quad_as_triangle` | — | [config_variables.h#L440](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L440) |
| `gfx_refresh_rate` | F1, bind | [config_variables.h#L436](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L436) |
| `gfx_render_thread_count` | — | [config_variables.h#L802](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L802) |
| `gfx_screen` | F1, bind | [config_variables.h#L416](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L416) |
| `gfx_screen_height` | F1, bind | [config_variables.h#L418](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L418) |
| `gfx_screen_refresh_rate` | F1, bind | [config_variables.h#L419](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L419) |
| `gfx_screen_width` | F1, bind | [config_variables.h#L417](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L417) |
| `gfx_text_overlay` | F1, bind | [config_variables.h#L438](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L438) |
| `gfx_vsync` | F1, bind | [config_variables.h#L432](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L432) |
| `gh_sort` | F1, bind | [config_variables.h#L394](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L394) |
| `gh_sort_order` | F1, bind | [config_variables.h#L395](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L395) |
| `http_allow_insecure` | — | [config_variables.h#L538](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L538) |
| `inp_controller_absolute` | F1, bind | [config_variables.h#L451](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L451) |
| `inp_controller_enable` | F1, bind | [config_variables.h#L449](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L449) |
| `inp_controller_guid` | F1 | [config_variables.h#L450](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L450) |
| `inp_controller_sens` | F1, bind | [config_variables.h#L452](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L452) |
| `inp_controller_tolerance` | F1, bind | [config_variables.h#L455](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L455) |
| `inp_controller_x` | F1, bind | [config_variables.h#L453](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L453) |
| `inp_controller_y` | F1, bind | [config_variables.h#L454](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L454) |
| `inp_ignored_modifiers` | F1, bind | [config_variables.h#L444](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L444) |
| `inp_ime_native_ui` | — | [config_variables.h#L446](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L446) |
| `inp_mousesens` | F1, bind | [config_variables.h#L442](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L442) |
| `inp_translated_keys` | F1, bind | [config_variables.h#L443](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L443) |
| `logappend` | — | [config_variables.h#L334](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L334) |
| `logfile` | — | [config_variables.h#L333](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L333) |
| `loglevel` | — | [config_variables.h#L335](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L335) |
| `password` | F1 | [config_variables.h#L329](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L329) |
| `player7_color_body` | F1 | [config_variables.h#L183](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L183) |
| `player7_color_decoration` | F1 | [config_variables.h#L187](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L187) |
| `player7_color_eyes` | F1 | [config_variables.h#L189](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L189) |
| `player7_color_feet` | F1 | [config_variables.h#L184](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L184) |
| `player7_color_hands` | F1 | [config_variables.h#L188](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L188) |
| `player7_color_marking` | F1 | [config_variables.h#L186](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L186) |
| `player7_skin` | F1 | [config_variables.h#L196](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L196) |
| `player7_skin_body` | F1 | [config_variables.h#L197](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L197) |
| `player7_skin_decoration` | F1 | [config_variables.h#L199](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L199) |
| `player7_skin_eyes` | F1 | [config_variables.h#L202](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L202) |
| `player7_skin_feet` | F1 | [config_variables.h#L201](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L201) |
| `player7_skin_hands` | F1 | [config_variables.h#L200](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L200) |
| `player7_skin_marking` | F1 | [config_variables.h#L198](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L198) |
| `player7_use_custom_color_body` | F1 | [config_variables.h#L190](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L190) |
| `player7_use_custom_color_decoration` | F1 | [config_variables.h#L192](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L192) |
| `player7_use_custom_color_eyes` | F1 | [config_variables.h#L195](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L195) |
| `player7_use_custom_color_feet` | F1 | [config_variables.h#L194](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L194) |
| `player7_use_custom_color_hands` | F1 | [config_variables.h#L193](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L193) |
| `player7_use_custom_color_marking` | F1 | [config_variables.h#L191](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L191) |
| `player_clan` | F1 | [config_variables.h#L326](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L326) |
| `player_color_body` | F1 | [config_variables.h#L176](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L176) |
| `player_color_feet` | F1 | [config_variables.h#L177](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L177) |
| `player_country` | F1 | [config_variables.h#L327](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L327) |
| `player_default_eyes` | F1, bind | [config_variables.h#L179](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L179) |
| `player_name` | F1 | [config_variables.h#L325](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L325) |
| `player_skin` | F1 | [config_variables.h#L178](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L178) |
| `player_use_custom_color` | F1 | [config_variables.h#L175](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L175) |
| `snd_ambient_volume` | F1, bind | [config_variables.h#L404](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L404) |
| `snd_background_music_volume` | F1, bind | [config_variables.h#L405](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L405) |
| `snd_buffer_size` | F1, bind | [config_variables.h#L397](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L397) |
| `snd_chat` | F1, bind | [config_variables.h#L411](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L411) |
| `snd_chat_volume` | F1, bind | [config_variables.h#L402](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L402) |
| `snd_enable` | F1, bind | [config_variables.h#L399](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L399) |
| `snd_enable_music` | F1, bind | [config_variables.h#L400](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L400) |
| `snd_game` | F1, bind | [config_variables.h#L408](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L408) |
| `snd_game_volume` | F1, bind | [config_variables.h#L403](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L403) |
| `snd_gun` | F1, bind | [config_variables.h#L409](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L409) |
| `snd_highlight` | F1, bind | [config_variables.h#L414](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L414) |
| `snd_long_pain` | F1, bind | [config_variables.h#L410](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L410) |
| `snd_nonactive_mute` | F1, bind | [config_variables.h#L407](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L407) |
| `snd_rate` | F1, bind | [config_variables.h#L398](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L398) |
| `snd_servermessage` | F1, bind | [config_variables.h#L413](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L413) |
| `snd_team_chat` | F1, bind | [config_variables.h#L412](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L412) |
| `snd_volume` | F1, bind | [config_variables.h#L401](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L401) |
| `stdout_output_level` | — | [config_variables.h#L336](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L336) |
| `steam_name` | — | [config_variables.h#L331](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L331) |
| `ui_close_window_after_changing_setting` | — | [config_variables.h#L242](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L242) |
| `ui_color` | — | [config_variables.h#L237](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L237) |
| `ui_colorize_gametype` | F1, bind | [config_variables.h#L240](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L240) |
| `ui_colorize_ping` | F1, bind | [config_variables.h#L239](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L239) |
| `ui_controller_sens` | F1, bind | [config_variables.h#L234](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L234) |
| `ui_mousesens` | F1, bind | [config_variables.h#L233](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L233) |
| `ui_page` | F1 | [config_variables.h#L229](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L229) |
| `ui_server_address` | F1 | [config_variables.h#L232](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L232) |
| `ui_settings_page` | F1, bind | [config_variables.h#L230](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L230) |
| `ui_smooth_scroll_time` | F1, bind | [config_variables.h#L235](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L235) |
| `ui_toolbox_page` | F1 | [config_variables.h#L231](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L231) |
| `ui_unread_news` | — | [config_variables.h#L243](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L243) |
