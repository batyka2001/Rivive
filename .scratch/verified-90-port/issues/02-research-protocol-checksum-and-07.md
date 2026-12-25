# 02: Research DDNet checksum protocol and 0.7 Sv_ServerSettings/Sv_GameMsg gaps

Type: research
Status: resolved
Blocked by: None

## Question

Investigate primary sources (DDNet 20.4 `81a2cb137` + current Rivive code in `src/client/` and `src/seven/`) to answer:

1. How do `NETMSG_CHECKSUM_REQUEST`, `NETMSG_CHECKSUM_RESPONSE`, and `NETMSG_CHECKSUM_ERROR` work in DDNet 20.4 (wire payload, hash inputs, when servers trigger them, client fallback if unhandled, and whether public DDNet servers require them)?
2. How does DDNet 20.4 `sixup_translate_game.cpp` handle 0.7 `Sv_ServerSettings` (team lock, vote conditions, command limits) and `Sv_GameMsg` (autobalance, race finish chat, kill suppression), and what exact pieces are currently missing or partial in Rivive's `src/seven/events.rs` (including **Dummy** interactions)?
3. Are `Sv_MyOwnMessage` / `MyOwnObject` / `MyOwnEvent` in `docs/PROTOCOL.md` purely upstream example stubs with zero production usage?

## Answer

Full cited report: [`02-protocol-checksum-and-07.md`](../research/02-protocol-checksum-and-07.md).

- **`NETMSG_CHECKSUM_*`**: Closed-source `libantibot` C++ struct/binary attestation (`sizeof(CClient)`, `sizeof(CGameClient)`, `io_current_exe()`). Open-source DDNet-Server never sends it; safe to ignore; impossible for a Rust client to emulate — candidate for `Out of scope`.
- **`MyOwn*` stubs**: Confirmed 100% example templates in `datasrc/network.py` with zero production usage; UUIDs already registered in `src/client/uuid_names.in`.
- **0.7 `Sv_ServerSettings` / `Sv_GameMsg` / `Sv_KillMsg` real gaps**: (1) `src/seven.rs:328` drops 0.7 world/self `Sv_KillMsg` when `killer < 0`; (2) `team_lock` does not disable the `Spectators` button in `src/desktop/pause.rs:547-550`; (3) `team_balance` is not enforced in `pause.rs`; (4) RCON admin bypass omits `spec_vote` and `kick_min` (`src/client/events.rs:81-104`); (5) inactive-client `GAMEMSG_TEAM_BALANCE_VICTIM` and `GAMEMSG_SPEC_INVALIDID` are hidden when the other tee (Main/Dummy) is active; (6) `RACEFLAG_KEEP_WANTED_WEAPON` (bit 2) unused, and `finish_as_chat()` lacks live 0.7 race verification.

