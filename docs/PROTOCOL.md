# Расширения протокола DDNet 20.4

Таблицы сопоставляют объявления DDNet с первым строковым литералом имени или UUID в `src/**/*.rs`. UUID вычисляется по [правилам DDNet](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/uuid_manager.cpp). Совпадение может вести на тест или константу. Обработку пакета нужно проверять отдельно. Прочерк означает, что литерал не найден. Динамические имена и массивы байтов могут не попасть в поиск. Примеры MyOwn включены для полноты списка.

Для обновления выполните `python3 tests/protocol_inventory.py` из каталога `rust-client`. Для проверки добавьте `--check`.

## Системные сообщения

Найдено совпадений по идентификатору — 20 из 20.

| Объявление DDNet | Имя расширения | Совпадение в Rust |
| --- | --- | --- |
| [`NETMSG_WHATIS`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L27) | `what-is@ddnet.tw` | [`extensions.rs#L5`](../src/client/extensions.rs#L5) |
| [`NETMSG_ITIS`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L28) | `it-is@ddnet.tw` | [`extensions.rs#L6`](../src/client/extensions.rs#L6) |
| [`NETMSG_IDONTKNOW`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L29) | `i-dont-know@ddnet.tw` | [`extensions.rs#L7`](../src/client/extensions.rs#L7) |
| [`NETMSG_RCONTYPE`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L31) | `rcon-type@ddnet.tw` | [`client.rs#L59`](../src/client.rs#L59) |
| [`NETMSG_MAP_DETAILS`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L32) | `map-details@ddnet.tw` | [`client.rs#L62`](../src/client.rs#L62) |
| [`NETMSG_CAPABILITIES`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L33) | `capabilities@ddnet.tw` | [`client.rs#L60`](../src/client.rs#L60) |
| [`NETMSG_CLIENTVER`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L34) | `clientver@ddnet.tw` | [`client.rs#L61`](../src/client.rs#L61) |
| [`NETMSG_PINGEX`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L35) | `ping@ddnet.tw` | [`client.rs#L63`](../src/client.rs#L63) |
| [`NETMSG_PONGEX`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L36) | `pong@ddnet.tw` | [`client.rs#L64`](../src/client.rs#L64) |
| [`NETMSG_CHECKSUM_REQUEST`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L37) | `checksum-request@ddnet.tw` | [`extensions.rs#L8`](../src/client/extensions.rs#L8) |
| [`NETMSG_CHECKSUM_RESPONSE`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L38) | `checksum-response@ddnet.tw` | [`extensions.rs#L9`](../src/client/extensions.rs#L9) |
| [`NETMSG_CHECKSUM_ERROR`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L39) | `checksum-error@ddnet.tw` | [`extensions.rs#L10`](../src/client/extensions.rs#L10) |
| [`NETMSG_REDIRECT`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L40) | `redirect@ddnet.org` | [`transition.rs#L5`](../src/client/transition.rs#L5) |
| [`NETMSG_RCON_CMD_GROUP_START`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L41) | `rcon-cmd-group-start@ddnet.org` | [`rcon.rs#L6`](../src/client/rcon.rs#L6) |
| [`NETMSG_RCON_CMD_GROUP_END`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L42) | `rcon-cmd-group-end@ddnet.org` | [`rcon.rs#L7`](../src/client/rcon.rs#L7) |
| [`NETMSG_MAP_RELOAD`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L43) | `map-reload@ddnet.org` | [`transition.rs#L6`](../src/client/transition.rs#L6) |
| [`NETMSG_RECONNECT`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L44) | `reconnect@ddnet.org` | [`transition.rs#L4`](../src/client/transition.rs#L4) |
| [`NETMSG_MAPLIST_ADD`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L45) | `sv-maplist-add@ddnet.org` | [`rcon.rs#L3`](../src/client/rcon.rs#L3) |
| [`NETMSG_MAPLIST_GROUP_START`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L46) | `sv-maplist-start@ddnet.org` | [`rcon.rs#L4`](../src/client/rcon.rs#L4) |
| [`NETMSG_MAPLIST_GROUP_END`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/src/engine/shared/protocol_ex_msgs.h#L47) | `sv-maplist-end@ddnet.org` | [`rcon.rs#L5`](../src/client/rcon.rs#L5) |

## Игровые сообщения

Найдено совпадений по идентификатору — 24 из 25.

| Объявление DDNet | Имя расширения | Совпадение в Rust |
| --- | --- | --- |
| [`Sv_MyOwnMessage`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L555) | `my-own-message@heinrich5991.de` | — |
| [`Cl_ShowDistance`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L559) | `show-distance@netmsg.ddnet.tw` | [`view.rs#L6`](../src/client/view.rs#L6) |
| [`Cl_ShowOthers`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L564) | `showothers@netmsg.ddnet.tw` | [`view.rs#L8`](../src/client/view.rs#L8) |
| [`Cl_CameraInfo`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L568) | `camera-info@netmsg.ddnet.org` | [`view.rs#L7`](../src/client/view.rs#L7) |
| [`Cl_PracticeTeleport`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L574) | `practice-teleport@netmsg.ddnet.org` | [`view.rs#L5`](../src/client/view.rs#L5) |
| [`Sv_TeamsState`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L579) | `teamsstate@netmsg.ddnet.tw` | [`demo.rs#L22`](../src/demo.rs#L22) |
| [`Sv_DDRaceTime`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L581) | `ddrace-time@netmsg.ddnet.tw` | [`events.rs#L7`](../src/client/events.rs#L7) |
| [`Sv_Record`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L587) | `record@netmsg.ddnet.tw` | [`events.rs#L8`](../src/client/events.rs#L8) |
| [`Sv_KillMsgTeam`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L592) | `killmsgteam@netmsg.ddnet.tw` | [`events.rs#L10`](../src/client/events.rs#L10) |
| [`Sv_YourVote`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L597) | `yourvote@netmsg.ddnet.org` | [`events.rs#L14`](../src/client/events.rs#L14) |
| [`Sv_RaceFinish`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L601) | `racefinish@netmsg.ddnet.org` | [`events.rs#L9`](../src/client/events.rs#L9) |
| [`Sv_CommandInfo`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L609) | `commandinfo@netmsg.ddnet.org` | [`chat.rs#L4`](../src/client/chat.rs#L4) |
| [`Sv_CommandInfoRemove`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L615) | `commandinfo-remove@netmsg.ddnet.org` | [`chat.rs#L5`](../src/client/chat.rs#L5) |
| [`Sv_VoteOptionGroupStart`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L619) | `sv-vote-option-group-start@netmsg.ddnet.org` | [`events.rs#L12`](../src/client/events.rs#L12) |
| [`Sv_VoteOptionGroupEnd`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L620) | `sv-vote-option-group-end@netmsg.ddnet.org` | [`events.rs#L13`](../src/client/events.rs#L13) |
| [`Sv_CommandInfoGroupStart`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L622) | `sv-commandinfo-group-start@netmsg.ddnet.org` | [`chat.rs#L6`](../src/client/chat.rs#L6) |
| [`Sv_CommandInfoGroupEnd`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L623) | `sv-commandinfo-group-end@netmsg.ddnet.org` | [`chat.rs#L8`](../src/client/chat.rs#L8) |
| [`Sv_ChangeInfoCooldown`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L625) | `change-info-cooldown@netmsg.ddnet.org` | [`events.rs#L5`](../src/client/events.rs#L5) |
| [`Sv_MapSoundGlobal`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L629) | `map-sound-global@netmsg.ddnet.org` | [`events.rs#L4`](../src/client/events.rs#L4) |
| [`Sv_PreInput`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L633) | `preinput@netmsg.ddnet.org` | [`preinput.rs#L9`](../src/physics/preinput.rs#L9) |
| [`Sv_SaveCode`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L650) | `save-code@netmsg.ddnet.org` | [`saves.rs#L4`](../src/client/saves.rs#L4) |
| [`Sv_ServerAlert`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L660) | `server-alert@netmsg.ddnet.org` | [`alert.rs#L5`](../src/client/alert.rs#L5) |
| [`Sv_ModeratorAlert`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L664) | `moderator-alert@netmsg.ddnet.org` | [`alert.rs#L6`](../src/client/alert.rs#L6) |
| [`Cl_EnableSpectatorCount`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L668) | `enable-spectator-count@netmsg.ddnet.org` | [`view.rs#L9`](../src/client/view.rs#L9) |
| [`Sv_MapInfo`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L672) | `map-info@netmsg.ddnet.org` | [`events.rs#L11`](../src/client/events.rs#L11) |

## Объекты и события

Найдено совпадений по идентификатору — 16 из 18.

| Объявление DDNet | Имя расширения | Совпадение в Rust |
| --- | --- | --- |
| [`MyOwnObject`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L242) | `my-own-object@heinrich5991.de` | — |
| [`DDNetCharacter`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L246) | `character@netobj.ddnet.tw` | [`snapshot.rs#L10`](../src/snapshot.rs#L10) |
| [`DDNetPlayer`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L264) | `player@netobj.ddnet.tw` | [`snapshot.rs#L26`](../src/snapshot.rs#L26) |
| [`GameInfoEx`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L271) | `gameinfo@netobj.ddnet.tw` | [`snapshot.rs#L29`](../src/snapshot.rs#L29) |
| [`DDRaceProjectile`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L282) | `projectile@netobj.ddnet.tw` | [`snapshot.rs#L12`](../src/snapshot.rs#L12) |
| [`DDNetLaser`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L291) | `laser@netobj.ddnet.tw` | [`snapshot.rs#L11`](../src/snapshot.rs#L11) |
| [`DDNetProjectile`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L304) | `ddnet-projectile@netobj.ddnet.tw` | [`snapshot.rs#L14`](../src/snapshot.rs#L14) |
| [`DDNetPickup`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L317) | `pickup@netobj.ddnet.tw` | [`snapshot.rs#L15`](../src/snapshot.rs#L15) |
| [`DDNetSpectatorInfo`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L326) | `spectator-info@netobj.ddnet.org` | [`view.rs#L10`](../src/client/view.rs#L10) |
| [`SpectatorCount`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L334) | `spectator-count@netobj.ddnet.org` | [`view.rs#L11`](../src/client/view.rs#L11) |
| [`Birthday:Common`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L367) | `birthday@netevent.ddnet.org` | [`snapshot.rs#L9`](../src/snapshot.rs#L9) |
| [`Finish:Common`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L369) | `finish@netevent.ddnet.org` | [`snapshot.rs#L7`](../src/snapshot.rs#L7) |
| [`MyOwnEvent`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L371) | `my-own-event@heinrich5991.de` | — |
| [`SpecChar`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L375) | `spec-char@netobj.ddnet.tw` | [`snapshot.rs#L28`](../src/snapshot.rs#L28) |
| [`SwitchState`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L381) | `switch-state@netobj.ddnet.tw` | [`snapshot.rs#L25`](../src/snapshot.rs#L25) |
| [`EntityEx`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L391) | `entity-ex@netobj.ddnet.tw` | [`snapshot.rs#L13`](../src/snapshot.rs#L13) |
| [`MapBestTime`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L398) | `map-best-time@netobj.ddnet.org` | [`snapshot.rs#L30`](../src/snapshot.rs#L30) |
| [`MapSoundWorld:Common`](https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/datasrc/network.py#L403) | `map-sound-world@netevent.ddnet.org` | [`snapshot.rs#L8`](../src/snapshot.rs#L8) |
