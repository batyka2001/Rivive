# Проверка числовых настроек F1 и привязок

Из [реестра имён](INTERFACES.md) выбраны настройки с поддержкой F1 и bind, объявленные через `MACRO_CONFIG_INT` в `engine/shared/config_variables.h` ревизии `81a2cb137` для Linux x86-64. Проверка запускает собранный клиент в Xvfb с пустым профилем. Значение берётся из ответа на `reset`, границы из сообщения о недопустимом числе в `+toggle`. Затем проверяется, что привязка принимает обе границы и отклоняет числа на единицу за каждой из них. В таблице приведены все расхождения. В скобках указан диапазон.

Проверено 182 настроек. У 174 совпадают и исходное значение, и обе границы. Расхождений — 8. Это сравнение чисел, игровое поведение проверяется отдельно.

| Настройка | DDNet | Rivive |
| --- | ---: | ---: |
| [`cl_antiping`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L20) | 0 (0…1) | 1 (0…1) |
| [`cl_refresh_rate_inactive`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L342) | 120 (0…10000) | 60 (0…10000) |
| [`cl_show_votes_after_voting`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L96) | 0 (0…1) | 1 (0…1) |
| [`cl_showfps`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L98) | 0 (0…1) | 1 (0…1) |
| [`cl_video_showhud`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L311) | 0 (0…1) | 1 (0…1) |
| [`snd_background_music_volume`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L405) | 30 (0…100) | 0 (0…100) |
| [`snd_chat_volume`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L402) | 30 (0…100) | 100 (0…100) |
| [`snd_game_volume`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/config_variables.h#L403) | 30 (0…100) | 100 (0…100) |

Запуск из `rust-client` — `bash tests/config_reference.sh ./rivive`. Для обновления после проверки расхождений добавьте `--update`. Необходимы Xvfb, xdotool, Python 3, cpp и Vulkan.
