# Research 02: DDNet Checksum Protocol, 0.7 `Sv_ServerSettings` / `Sv_GameMsg` Gaps, and `MyOwn*` Stubs

Primary sources audited:
- **Upstream DDNet 20.4** commit `81a2cb137033e75048ef3427432bc381720f6766` (`https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/...`)
- **Upstream Teeworlds 0.7.5** tag `0.7.5` (`https://github.com/teeworlds/teeworlds/blob/0.7.5/...`) for native 0.7 UI and `GameDataRace` semantics
- **Rivive** local workspace `/root/Rivive` (`src/client/`, `src/seven/`, `src/desktop/`, `src/snapshot.rs`, `tests/`, `docs/`)

---

## 1. DDNet Checksum Protocol (`NETMSG_CHECKSUM_REQUEST` / `RESPONSE` / `ERROR`)

### 1.1 UUIDs and Transport Framing

Declared as system extension messages in DDNet `src/engine/shared/protocol_ex_msgs.h:37-39` (UUIDv3 under `TEEWORLDS_NAMESPACE = e05ddaaa-c4e6-4cfb-b642-5d48e80c0029`, `src/engine/shared/uuid_manager.cpp`):

| Constant | Extension Name | UUID | Direction |
| --- | --- | --- | --- |
| `NETMSG_CHECKSUM_REQUEST` | `checksum-request@ddnet.tw` | `60a7cef1-2ecc-3ed4-b138-00fd0c8f5994` | Server → Client |
| `NETMSG_CHECKSUM_RESPONSE` | `checksum-response@ddnet.tw` | `88fc61ec-5a3c-3fc3-8dfa-fd3b715db9e0` | Client → Server |
| `NETMSG_CHECKSUM_ERROR` | `checksum-error@ddnet.tw` | `090960d1-4000-3fd5-9670-4976ae702a6a` | Client → Server |

All three are encoded as `NETMSG_EX` system messages (`varint((0 << 1) | 1) = 0x01`, followed by the 16-byte UUID). Because `src/engine/client/sixup_translate_system.cpp:12` passes through every system extension ID strictly between `NETMSG_WHATIS` and `NETMSG_RCON_CMD_GROUP_END`, the protocol works identically on both 0.6 and 0.7 connections, and on both `CONN_MAIN` and `CONN_DUMMY` (`src/engine/client/client.cpp:1992-2007`).

Rivive already includes all three UUIDs in `src/client/uuid_names.in:5,38,53` for `NETMSG_WHATIS` discovery (excluded from `docs/PROTOCOL.md` by `tests/protocol_inventory.py:24` because `uuid_names.in` is not an `.rs` implementation).

### 1.2 Exact Wire Payloads

From `src/engine/client/client.cpp:1992-2007` and `4436-4528`:

1. **`NETMSG_CHECKSUM_REQUEST`** (Server → Client; accepted regardless of `NET_CHUNKFLAG_VITAL`):
   - `header`: `0x01` (`NETMSG_EX`, `Sys = true`)
   - `msg_uuid`: 16 raw bytes (`checksum-request@ddnet.tw`)
   - `challenge_uuid` (`CUuid`): 16 raw bytes (per-request nonce / correlation ID)
   - `Start`: Teeworlds variable-length `int` (`pUnpacker->GetInt()`)
   - `Length`: Teeworlds variable-length `int` (`pUnpacker->GetInt()`)
   - If unpacking `challenge_uuid` fails (`client.cpp:1994-1998`), the client returns silently without sending an error.

2. **`NETMSG_CHECKSUM_RESPONSE`** (Client → Server; sent with `MSGFLAG_VITAL`):
   - `header`: `0x01`
   - `msg_uuid`: 16 raw bytes (`checksum-response@ddnet.tw`)
   - `challenge_uuid`: 16 raw bytes (echoed from request)
   - `digest`: 32 raw bytes (`SHA256_DIGEST`)

3. **`NETMSG_CHECKSUM_ERROR`** (Client → Server; sent with `MSGFLAG_VITAL` whenever `HandleChecksum` returns non-zero):
   - `header`: `0x01`
   - `msg_uuid`: 16 raw bytes (`checksum-error@ddnet.tw`)
   - `challenge_uuid`: 16 raw bytes (echoed from request)
   - `error_code`: Teeworlds `int`:
     - `1`: unpacker error reading `Start` or `Length` (`client.cpp:4440-4443`)
     - `2`: `Start < 0 || Length < 0 || Start > INT_MAX - Length` (`client.cpp:4444-4447`)
     - `3`: `End > sizeof(CChecksumData)` and `io_current_exe()` unavailable or `io_length` < 0 (`client.cpp:4480-4490`)
     - `4`: `End - sizeof(CChecksumData) > m_OwnExecutableSize` (read past executable EOF) (`client.cpp:4491-4494`)
     - `5`: `io_seek` failed on `m_OwnExecutable` (`client.cpp:4511-4514`)

### 1.3 What Data Is Hashed

`CClient::HandleChecksum` (`src/engine/client/client.cpp:4436-4528`) computes `SHA-256` over the concatenation of:

1. `Salt` (16 bytes): `DDNET_CHECKSUM_SALT`, defaulting to `db877f2b-2ddb-3ba6-9f67-a6d169ec671d` (`salt@checksum.ddnet.tw`, `client.cpp:4425-4434`, overridable at compile time).
2. `Uuid` (16 bytes): the request's `challenge_uuid`.
3. `Start` (4 bytes, **big-endian** `uint32_t`, `uint_to_bytes_be`).
4. `End = Start + Length` (4 bytes, **big-endian** `uint32_t`, `uint_to_bytes_be`).
5. Slice `[Start, End)` of a virtual byte buffer formed by concatenating:
   - **Region A `[0, sizeof(CChecksumData))`**: raw in-memory bytes of `union CChecksum` (`src/engine/client/checksum.h:6-34`), containing:
     - `m_SizeofData` (`sizeof(CChecksumData)`), `m_aVersionStr[128]` (`GAME_NAME " " GAME_RELEASE_VERSION " (platform; arch)"`), `m_Version` (`GameClient()->DDNetVersion()`), `m_aOsVersion[256]`, `m_Start` (`time_get()`), `m_Random` (`secure_random_fill`), `m_SizeofClient` (`sizeof(CClient)`), `m_SizeofConfig` (`sizeof(CConfig)`) (`client.cpp:4408-4423`).
     - `m_SizeofGameClient` (`sizeof(CGameClient)`), `m_NumComponents`, and `m_aComponentsChecksum[64]` (each `CComponent::Sizeof()`) (`src/game/client/gameclient.cpp:433-444`).
     - `m_Zoom` (live `ShowDistanceZoom`, updated in `src/game/client/gameclient.cpp:2368`).
     - `m_Config`: zeroed and refilled on every request with `Start <= sizeof(CChecksumData)` from all config variables matching `((Flags & CFGFLAG_CLIENT) == 0 || (Flags & CFGFLAG_INSENSITIVE) != 0)` (`client.cpp:4455-4476`).
     - `m_NumCommands` and `m_aCommandsChecksum[1024]`: populated by `CConsole::InitChecksum` (`src/engine/shared/console.cpp:410-425`), packing `(name[0]) | (name[1] << 8) | (((uintptr_t)pfnCallback & 0xfff) << 16)`.
     - `m_NumFiles`, `m_NumExtra`, `m_aFiles[1024]`: generated at build time by `scripts/checksum.py` (`CMakeLists.txt:3420-3448`) as truncated 32-bit SHA-256 prefixes of every C++ source file in `CHECKSUM_SRC` (empty in `DEV` builds) plus 22 CMake build-configuration strings from `cmake/checksummed_extra.txt`.
   - **Region B `[sizeof(CChecksumData), sizeof(CChecksumData) + m_OwnExecutableSize)`**: raw bytes of the client's own binary on disk (`io_current_exe()`, `client.cpp:4478-4520`).

### 1.4 Server Triggers, Client Fallback, and Public DDNet Server Requirement

- **Open-source DDNet 20.4 server (`ddnet/ddnet` `81a2cb137`)**: There are **zero** references to `NETMSG_CHECKSUM_REQUEST`, `NETMSG_CHECKSUM_RESPONSE`, or `NETMSG_CHECKSUM_ERROR` anywhere in `src/engine/server/` or `src/game/server/`. The feature was added in commit `1820a0e168` (*"Add some checksum functions to the client"*, 2022-01-31) purely as a client-side endpoint for DDNet's external antibot module.
- **How official public DDNet servers trigger it**: `src/engine/server/antibot.cpp`, `src/antibot/antibot_interface.h`, and `src/engine/server/server.cpp:3152` hook a dynamically/statically linked antibot module (`-DANTIBOT=ON`, closed-source `libantibot` on official DDNet servers) that can inject raw server packets (`CAntibot::Send` → `Server()->SendMsgRaw`) and intercept client responses (`AntibotOnEngineClientMessage` returning `true` before `ProcessClientPacket`). Because official `libantibot` is closed-source, exact trigger schedules, queried byte ranges, and scoring thresholds on public DDNet servers cannot be verified from open source.
- **What happens if a client ignores `NETMSG_CHECKSUM_REQUEST`**:
  - In Rivive (`src/client.rs:1540-1575`) and vanilla Teeworlds 0.6/0.7 clients, an unhandled `NETMSG_EX` system UUID falls through to a no-op (`_ => {}`) without disconnecting or corrupting packet parsing.
- **Do public DDNet servers require it?**
  - **Self-hosted / open-source DDNet-Server (`-DANTIBOT=OFF`)**: Never sends `NETMSG_CHECKSUM_REQUEST`.
  - **Official public DDNet servers (`-DANTIBOT=ON`)**: Public DDNet servers accept vanilla Teeworlds 0.6/0.7 clients and open-source third-party clients, none of which implement DDNet's `CChecksumData` layout or binary hashes. Furthermore, because `HandleChecksum` hashes C++-compiler-dependent struct layouts (`sizeof(CClient)`, `sizeof(CGameClient)`, `CConfig`, callback pointer bits, C++ source hashes) and the DDNet C++ executable binary itself, **a Rust client cannot produce a checksum matching an official DDNet build**. Implementing a fake responder or returning `NETMSG_CHECKSUM_ERROR` provides no protocol interoperability and could look more suspicious to `libantibot` than cleanly ignoring the DDNet-C++-only challenge.
  - **Honest caveat**: Whether closed-source `libantibot` treats a missing `NETMSG_CHECKSUM_RESPONSE` as an elevated heuristic signal if a client advertises a recent official DDNet version via `NETMSG_CLIENTVER` cannot be proven from public source alone and would require live testing on an official server if desired.
  - **Recommendation for Rivive**: Treat `NETMSG_CHECKSUM_REQUEST`/`RESPONSE`/`ERROR` as **explicitly out-of-scope DDNet C++ binary attestation** (not a missing gameplay/protocol feature). Keep `uuid_names.in` as-is for `NETMSG_WHATIS` discovery and continue ignoring incoming `NETMSG_CHECKSUM_REQUEST` packets cleanly.

---

## 2. 0.7 `Sv_ServerSettings`, `Sv_GameMsg`, and Race Flags: Upstream vs Rivive (Including Dummy)

### 2.1 `Sv_ServerSettings` (0.7 Game Msg 17)

#### Upstream behavior
- **DDNet 20.4 (`src/game/client/sixup_translate_game.cpp:270-287`, `src/engine/shared/translation_context.h:18-48`)**:
  - Unpacks all 6 fields (`m_KickVote`, `m_KickMin`, `m_SpecVote`, `m_TeamLock`, `m_TeamBalance`, `m_PlayerSlots`) into a **single shared** `m_TranslationContext.m_ServerSettings`.
  - Emits `"Teams were locked"` / `"Teams were unlocked"` to `m_Chat` on `m_TeamLock` transitions (`sixup_translate_game.cpp:275-278`). Because the struct is shared across main and dummy, when both connections receive the same `Sv_ServerSettings`, only the first triggers the chat line.
  - **Intentionally unused in DDNet's UI/voting/commands**: `src/engine/shared/translation_context.h:18-23` explicitly states: *"this class is not used / it could be used in the in game menu to grey out buttons and similar / but that can not be done without mixing it into the 0.6 code so it is out of scope for ddnet"*.
  - `Sv_Team` cooldown tracking (`m_TeamCooldownTick`) is also commented out in `sixup_translate_game.cpp:244-248`.
  - **DDNet-Server 20.4** (`src/game/server/gamecontext.cpp:822-832`) sends `m_KickVote = sv_vote_kick`, `m_KickMin = sv_vote_kick_min`, `m_SpecVote = sv_vote_spectate`, `m_TeamLock = 0`, `m_TeamBalance = 0`, `m_PlayerSlots = MaxClients - sv_spectator_slots`.
- **Vanilla Teeworlds 0.7.5 (`src/game/client/components/menus_ingame.cpp:29-44, 116-150, 692-706`)**:
  - `m_TeamLock`: disables joining/switching teams **and** disables moving to spectators (`pInfo->m_AllowSpec = false`, lines 33-36).
  - `m_PlayerSlots`: blocks joining from spectator when active players `>= m_PlayerSlots` (line 38).
  - `m_TeamBalance`: blocks joining Red (`RedNew - BlueNew >= 2`) or Blue (`BlueNew - RedNew >= 2`) (lines 120, 146).
  - `m_KickVote`, `m_KickMin`, `m_SpecVote`: gate player-vote UI, with **RCON auth (`!Authed`) bypassing all three** (lines 692-706).

#### Rivive status: Already Implemented vs Missing / Partial

| Capability | Status in Rivive | Primary Source & Details |
| --- | --- | --- |
| Parse all 6 `Sv_ServerSettings` fields, atomic validation, reset on `map_change` | **Implemented** | `src/seven/events.rs:5-23, 51-62`, `src/seven.rs:201-210`. Scoped per `Session` (separate for Main and Dummy). |
| `"Teams were locked"` / `"Teams were unlocked"` chat on `team_lock` change | **Implemented** | `src/seven/events.rs:54-61`. Tested in `src/seven/events.rs:186-235` and `tests/vanilla7.rs:270-279`. |
| `Sv_Team` cooldown (`team_unlock_tick`) per connection + pause menu countdown | **Implemented** *(beyond DDNet 20.4)* | `src/seven.rs:312-315`, `src/client/events.rs:68-78`, `src/desktop/pause.rs:565-568, 625`. |
| `player_slots` limit when joining from spectators | **Implemented** *(beyond DDNet 20.4)* | `src/desktop/pause.rs:554-560` disables join button (`Full` / `Мест нет`). |
| `team_lock` disables join from spectator and Red↔Blue switch | **Implemented** *(beyond DDNet 20.4)* | `src/desktop/pause.rs:552-553, 621-624`. |
| `team_lock` disables **Spectators** button when already in-game | **MISSING** | `src/desktop/pause.rs:547-550` uses `.filter(\|_\| observer)`, so `join_block` is `None` for active players. Unlike Teeworlds 0.7 `menus_ingame.cpp:33-36` (`m_AllowSpec = false`), active players still see an enabled `Spectators` button while `team_lock` is true. |
| `team_balance` team-button gating (`new_target - new_other >= 2`) | **MISSING** | `rules.team_balance` is stored (`src/seven/events.rs:10`) and printed in F1 `server_info` (`src/desktop/console.rs:1434`), but **never read in `src/desktop/pause.rs`** (neither observer Red/Blue at lines 575-577 nor active-player switch at lines 614-633). |
| `kick_vote`, `kick_min`, `spec_vote` gating in client API + voting UI | **Partial** | `src/client/events.rs:81-156`, `src/desktop/voting.rs:277-297`, verified in `tests/sixup.rs:527-603` and `tests/sixup_gui.sh:76`. **Gap**: RCON admin bypass is only applied to `kick_vote` (`events.rs:83`); `spec_vote` (`events.rs:84`) and `kick_minimum_unmet()` (`events.rs:90-104`) do **not** bypass when `self.rcon.authenticated` is true (Teeworlds 0.7 `menus_ingame.cpp:705` bypasses all three for authed admins). |
| `server_info` display of all 6 settings | **Implemented** | `src/desktop/console.rs:1431-1440` (reads `self.active_client().server_settings7()`). |
| Command limits (`team <n>` in console) | **Matches upstream** | `src/desktop/console.rs:1859` / `src/client.rs:916-919` forwards `Cl_SetTeam` directly; server enforces authoritatively (same as Teeworlds 0.7 & DDNet). |
| Dummy per-connection settings & UI sync | **Implemented** | Each `Client` holds its own `Session.settings` and `team_unlock_tick`; `pause.rs`, `voting.rs`, and `console.rs` all query `self.active_client()`, and `voting.rs:94` resets state on dummy swap. No duplicated `"Teams were locked"` chat line because each client has its own `messages`. |

### 2.2 `Sv_GameMsg` (0.7 Game Msg 21), `Sv_KillMsg`, and Race Flags (`GameDataRace`)

#### Upstream behavior
- **DDNet 20.4 `Sv_GameMsg` (`src/game/client/sixup_translate_game.cpp:632-755`)**:
  - Handles all 11 `GAMEMSG_*` (`0..=10`):
    - `0` (`TEAM_SWAP`), `1` (`SPEC_INVALIDID`), `2` (`TEAM_SHUFFLE`), `3` (`TEAM_BALANCE`) → `SendChat(...)`.
    - `4` (`CTF_DROP`), `5` (`CTF_RETURN`), `8` (`CTF_GRAB`) → `SOUND_CTF_DROP`, `SOUND_CTF_RETURN`, `SOUND_CTF_GRAB_EN` only when `Conn == g_Config.m_ClDummy`.
    - `6` (`TEAM_ALL`), `7` (`TEAM_BALANCE_VICTIM`) → `m_Broadcast.DoBroadcast(...)` **without** filtering by `Conn == g_Config.m_ClDummy`.
    - `9` (`CTF_CAPTURE`) → `SOUND_CTF_CAPTURE` (if active conn), `m_aStats[ClientId].m_FlagCaptures++` directly by `ClientId`, plus `SendChat` with ` (%.2f seconds)` when `<= 60s`.
    - `10` (`GAME_PAUSED`) → `SendChat("'<name>' initiated a pause")`.
  - **Dummy filter (`SendChat`, lines 638-645)**: drops chat from the inactive connection (`if(Conn != g_Config.m_ClDummy) return;`) **except** for `GAMEMSG_TEAM_BALANCE_VICTIM` and `GAMEMSG_SPEC_INVALIDID` so messages directed specifically to the inactive tee are still shown.
- **DDNet 20.4 `Sv_KillMsg` (`src/game/client/sixup_translate_game.cpp:593-605`)**:
  - Translates 0.7 `m_Killer < 0` (`-1` world/game, `-2` self, per `datasrc/seven/network.py:293`) to `pMsg->m_Killer = pMsg7->m_Victim` so 0.6 handlers accept it.
- **DDNet 20.4 `Sv_RaceFinish` & `GameDataRace`**:
  - `Sv_RaceFinish` is translated to 0.6 `NETMSGTYPE_SV_RACEFINISH` (`sixup_translate_game.cpp:288-300`) and rendered by `CInfoMessages::OnRaceFinishMessage` (`src/game/client/components/infomessages.cpp:277-302`).
  - **DDNet 20.4 does NOT parse `NETOBJTYPE_GAMEDATARACE` in `src/game/client/sixup_translate_snapshot.cpp`** and never checks `RACEFLAG_HIDE_KILLMSG` or `RACEFLAG_FINISHMSG_AS_CHAT`.
  - **DDNet-Server 20.4** (`src/game/server/gamecontroller.cpp:664-671`) sends `GameDataRace` with `m_Precision = 2` and `m_RaceFlags = protocol7::RACEFLAG_KEEP_WANTED_WEAPON` (bit 2 = `4`), never setting bit 0 (`HIDE_KILLMSG`) or bit 1 (`FINISHMSG_AS_CHAT`).
- **Vanilla Teeworlds 0.7.5 (`src/game/client/components/infomessages.cpp:36-40, 86-126`)**:
  - `RACEFLAG_HIDE_KILLMSG` (bit 0 = `1`): skips adding `INFOMSG_KILL` when `GAMEFLAG_RACE` is active.
  - `RACEFLAG_FINISHMSG_AS_CHAT` (bit 1 = `2`): prints finishes to chat (`m_pChat->AddLine`) instead of the kill/info feed (records always print to chat with `(%s seconds faster)` when `m_Diff < 0`, and non-record finishes only print to chat when bit 1 is set).

#### Rivive status: Already Implemented vs Missing / Partial / Bugs

| Capability | Status in Rivive | Primary Source & Details |
| --- | --- | --- |
| All 11 `Sv_GameMsg` variants (`0..=10`), including dual sound+chat on `CTF_CAPTURE` | **Implemented** | `src/seven/events.rs:110-156`, unit-tested in `src/seven/events.rs:280-335`; `swap`/`shuffle`/`capture` tested live in `tests/vanilla7.rs:280-288` & CTF scenario. |
| Suppress duplicate CTF sounds from inactive Dummy connection | **Implemented** | `src/desktop/dummy.rs:602-608` clears `sounds` on the inactive `Client` every update. |
| **0.7 `Sv_KillMsg` with negative `m_Killer` (`-1` / `-2`)** | **BUG / MISSING** | `src/seven.rs:328` forwards 0.7 `Sv_KillMsg` (ID 5) verbatim (`5 => Message::game(4).bytes(r.0)`) **without** mapping `killer < 0` to `victim` (unlike `sixup_translate_game.cpp:599-600`). Then `src/client/events.rs:215` checks `if (0..128).contains(&killer)`, **silently dropping** every 0.7 world/void/self death where a 0.7 server sends `-1` or `-2` — skipping `stats.kill`, `Notice::Kill`, AND local run/ghost/race-demo reset! (Not caught against DDNet-Server because DDNet-Server's 0.6→0.7 `SendPackMsgTranslate` in `src/engine/server.h:197-205` already sets `m_Killer = m_Victim`.) |
| **Inactive-connection `GAMEMSG_TEAM_BALANCE_VICTIM` (`7`) and `GAMEMSG_SPEC_INVALIDID` (`1`) with Dummy** | **MISSING** | Rivive renders chat and broadcasts solely from `app.active_client()` (`src/desktop/draw.rs:686, 1292, 1376`) and drops inactive `ServerText::Broadcast` (`src/desktop/server_text.rs:46-48`). If the server autobalances the **inactive** tee (e.g., Dummy while Main is controlled), `GAMEMSG_TEAM_BALANCE_VICTIM` lands only on `dummy.client.broadcast` and is **never shown or logged** (unlike DDNet `sixup_translate_game.cpp:638-645, 706`, which intentionally shows per-client `TEAM_BALANCE_VICTIM` and `SPEC_INVALIDID` regardless of `Conn != g_Config.m_ClDummy`). |
| `GAMEMSG_CTF_CAPTURE` (`9`) statboard `captures` counter | **Partial / Fragile** | Unlike DDNet (`m_aStats[ClientId].m_FlagCaptures++`, `sixup_translate_game.cpp:726`), Rivive does not increment `stats.captures` by `ClientId`; instead `src/client/chat.rs:249` + `src/client/stats.rs:140-150` parses `"flag was captured by '<name>'"` and credits the first playing slot with that name (wrong player if two players share a name). |
| `GAMEMSG_CTF_GRAB` (`8`) team-dependent sound | **Matches DDNet, partial vs vanilla 0.7** | `src/seven/events.rs:133-136` always emits `sound(38)` (`SOUND_CTF_GRAB_EN`), matching DDNet `sixup_translate_game.cpp:710-713`; vanilla Teeworlds 0.7.5 (`gameclient.cpp:712-721`) plays `SOUND_CTF_GRAB_PL` (37) vs `SOUND_CTF_GRAB_EN` (38) depending on local/spectated team. |
| `GameDataRace` parsing (`best_time`, `precision`, `race_flags`) + `RACEFLAG_HIDE_KILLMSG` + `RACEFLAG_FINISHMSG_AS_CHAT` | **Implemented (partial details, untested live)** *(beyond DDNet 20.4)* | `src/seven.rs:592-600`, `src/snapshot.rs:337-345`, `src/client/events.rs:220, 317-339`, unit-tested via loopback in `src/client/events.rs:559-592`. **Partial gaps**: (1) `finish_as_chat()` calls `self.echo(...)` (`sender: -2`, `server: false` client-local color) instead of system chat (`***` / `server: true`), ignores `cl_show_chat_system`, and omits time `difference` (`events.rs:317-330`); (2) never verified on a live 0.7 race server setting bits 0/1 (DDNet-Server only sets bit 2); (3) `RACEFLAG_KEEP_WANTED_WEAPON` (bit 2 = `4`, actually sent by DDNet-Server `gamecontroller.cpp:670`) is stored in `race7[2]` but **never read** in Rivive. |
| Live autobalance (`GAMEMSG_TEAM_BALANCE` + `GAMEMSG_TEAM_BALANCE_VICTIM`) test with Main + Dummy | **MISSING** | Unit-tested in `src/seven/events.rs:280-335`, but `tests/vanilla7.rs` does not yet trigger autobalance with Main + Dummy connected (`docs/REMAINING.md:37`). |

---

## 3. `Sv_MyOwnMessage`, `MyOwnObject`, and `MyOwnEvent`

Confirmed directly from upstream DDNet 20.4 (`81a2cb137033e75048ef3427432bc381720f6766`):

- **Only declarations**: All three exist solely in `datasrc/network.py`:
  - `MyOwnObject` (`"my-own-object@heinrich5991.de"`, single `NetIntAny("m_Test")`) — `datasrc/network.py:242-244`
  - `MyOwnEvent` (`"my-own-event@heinrich5991.de"`, single `NetIntAny("m_Test")`, even declared as `NetObjectEx` rather than `NetEventEx`) — `datasrc/network.py:371-373`
  - `Sv_MyOwnMessage` (`"my-own-message@heinrich5991.de"`, single `NetIntAny("m_Test")`) — `datasrc/network.py:555-557`
- **Zero production usage**: Neither `src/engine/`, `src/game/client/`, `src/game/server/`, `src/test/`, nor `datasrc/compile.py` references `MyOwnObject`, `MyOwnEvent`, or `Sv_MyOwnMessage` anywhere outside auto-generated protocol definitions (`RegisterUuids` / `CNetObjHandler`). They are purely author (`heinrich5991`) example templates demonstrating UUID-based protocol extensions.
- **Rivive status**: All three UUIDs are already present in `src/client/uuid_names.in:7,8,10` for `NETMSG_WHATIS` lookup. `docs/PROTOCOL.md:3` and `docs/REMAINING.md:49` already note that they are example stubs not counted as missing features. **No implementation is needed in Rivive.**
