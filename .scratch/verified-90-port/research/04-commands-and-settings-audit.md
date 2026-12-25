# Research 04: Missing Console Commands, 38 Settings, and `docs/MENUS.md` Audit

- **Ticket**: `.scratch/verified-90-port/issues/04-research-commands-and-settings-audit.md`
- **Primary sources**:
  - Local Rivive tree (`/root/Rivive`): `docs/INTERFACES.md`, `docs/MENUS.md`, `docs/PORT.md`, `docs/REMAINING.md`, `GLOSSARY.md`, `src/desktop/interfaces.rs`, `src/desktop/console.rs`, `src/desktop/console/script.rs`, `src/desktop/prefs.rs`, `src/desktop/settings.rs`, `src/desktop/settings/rows.rs`, `src/desktop/settings/options.rs`, `src/desktop/settings/display.rs`, `src/desktop/settings/files.rs`, `src/desktop/hud.rs`, `src/desktop/voting.rs`, `src/desktop/touch.rs`, `src/desktop/pause.rs`, `src/desktop/ui.rs`, `src/desktop/browser/latency.rs`, `src/desktop/browser/favorites.rs`, `src/desktop/vulkan.rs`, `src/desktop/scene.rs`, `src/client/resume.rs`, `tests/menu_inventory.py`.
  - Upstream DDNet 20.4 revision `81a2cb137033e75048ef3427432bc381720f6766` (`https://github.com/ddnet/ddnet/blob/81a2cb137033e75048ef3427432bc381720f6766/...`).
- **Scope reference**: **In-Scope Core** = playable Linux/Vulkan 0.6/0.7 client (excluding Group 51 auto-updater/Steam/Discord, decorative map editor tools, full multi-language i18n catalog, OpenGL-only settings, and Windows parity; see `GLOSSARY.md` and `.scratch/verified-90-port/map.md`).

---

## 1. The 3 Missing Console Commands

`docs/INTERFACES.md` compares literal one-line `Register(..., CFGFLAG_CLIENT, ...)` calls in DDNet `81a2cb137` against `console::COMMANDS`, `settings::NAMES`, etc. in `src/desktop/interfaces.rs`: **110 / 113** command names match; **3** are missing. None of the 3 appear anywhere in `/root/Rivive/src/`.

| Command | DDNet Signature & Flags | Primary-Source Behavior | Relevance to In-Scope Core | Recommendation |
| --- | --- | --- | --- | --- |
| `benchmark_quit` | `i[seconds] r[file]`, `CFGFLAG_CLIENT \| CFGFLAG_STORE` | Opens `file` (`IStorage::TYPE_ABSOLUTE`) and records `m_BenchmarkStopTime = time_get() + time_freq() * Seconds` (`client.cpp#L4374-4386`, `L4721`). On each rendered frame, writes `"Frametime %d us\n"` (`(int)(m_RenderFrameTime * 1000000)`), then closes the file and calls `Quit()` once time expires (`client.cpp#L3498-3509`). | **Low (Developer/benchmarking only)**. Not needed for normal playability; Rivive already benchmarks GPU/CPU rendering via `benchmark_demo_frames` (`docs/PORT.md`). | **Optional (P3)** — trivial (~20 LOC) if automated live-window frame-time benchmarking parity with DDNet CLI scripts is desired. |
| `dbg_lognetwork` | `""`, `CFGFLAG_SERVER \| CFGFLAG_CLIENT` | Toggles raw UDP packet logging on/off (`engine.cpp#L33-53`, `L103`). When enabled, creates `dumps/network_sent_<timestamp>.txt` and `dumps/network_recv_<timestamp>.txt` in the save dir (`CNetBase::OpenLog`, `network.cpp#L494-532`) and writes binary `(Type, DataSize, RawBytes)` records with immediate flush on every sent/received packet (`network.cpp#L202-208`, `L261-267`, `L301-307`, `L402-408`). | **Low (Developer protocol debugging only)**. Not a playable-client feature; on Linux, `tcpdump`/Wireshark already capture UDP traffic, though in-client dumps isolate pre-socket packets. | **Defer / Optional (P3)** — only useful as an internal protocol-debugging aid. |
| `leak_ip_address_to_all_servers` | `""`, `CFGFLAG_CLIENT` | Iterates all entries currently in `m_vpServerlist`, sorts by first IP address ignoring port, groups servers sharing an IP, picks one random server per unique host (`secure_rand_below`), sets `m_RequestIgnoreInfo = true`, and queues a direct UDP ping (`QueueRequest`) to measure real latency for every host (`serverbrowser.cpp#L126`, `L214-271`). Deliberately named to warn that pinging exposes the client's IP to every server host. *(Distinct from per-favorite `Leak IP` / `add_favorite <ip> allow_ping` in `menus_browser.cpp#L1227`, which Rivive already supports in `src/desktop/browser/favorites.rs#L112-129`.)* | **Medium (Playable browser parity)**. Rivive already shares measured host-IP latency across ports in `src/desktop/browser/latency.rs#L96-103` and supports F7 single-server ping + `br_max_requests`. This command lets players populate real pings across the public browser for ping-sorted browsing. | **In-Scope Candidate (P2)** — fits cleanly onto Rivive's existing `Browser::latency` + `contact` worker pool (`src/desktop/browser/favorites.rs#L221-257`). |

---

## 2. Complete Classification of All 38 Missing Settings (`docs/INTERFACES.md`)

`docs/INTERFACES.md` lists **423** `CFGFLAG_CLIENT` `MACRO_CONFIG_*` variables from DDNet `81a2cb137`: **385** match Rivive's console/bind lists and **38** are missing. Grep verification across `/root/Rivive/src/` confirms **0 of the 38** are currently implemented or aliased.

Summary of the 38 missing settings:
- **Bucket (a) OpenGL-only / Vulkan-architecture-inapplicable (`Out of scope`)**: **10**
- **Bucket (b) Decorative editor / Steam-Discord-updater / Windows-only / Optional non-core (`Out of scope`)**: **5**
- **Bucket (c) Playable Linux/Vulkan client settings worth implementing or aliasing**: **23** (**3 P1**, **9 P2**, **11 P3**)
- **Total**: `10 + 5 + 23 = 38`

### Bucket (a): OpenGL-only / Vulkan-inapplicable (`Out of scope`) — 10 settings

| # | Setting | DDNet Definition (`config_variables.h`) | Primary-Source Evidence & Rationale |
| --- | --- | --- | --- |
| 1 | `gfx_gl_major` | `#L772,L774,L776` (`int`, def `1`/`3`, `1..10`) | OpenGL context major version (`backend_sdl.cpp#L617-660`). Under Vulkan, DDNet only overwrites it with `BACKEND_VULKAN_VERSION_MAJOR` as a legacy SDL status slot. Rivive is Vulkan-only (`src/desktop/vulkan.rs`). |
| 2 | `gfx_gl_minor` | `#L779,L781` (`int`, def `1`/`3`, `0..10`) | OpenGL context minor version (`backend_sdl.cpp#L619-661`). |
| 3 | `gfx_gl_patch` | `#L783` (`int`, def `0`, `0..10`) | OpenGL context patch version (`backend_sdl.cpp#L621-662`). |
| 4 | `gfx_3d_texture_analysis_ran` | `#L788` (`int`, def `0`, `0..1`) | OpenGL-only cache flag recording whether `IsTileMapAnalysisSucceeded()` passed for OpenGL 3D/2D-array textures (`backend_opengl.cpp#L1794-1802`). |
| 5 | `gfx_3d_texture_analysis_renderer` | `#L789` (`str[128]`, def `""`) | OpenGL-only `GL_RENDERER` cache string paired with `gfx_3d_texture_analysis_ran` (`backend_opengl.cpp#L1794,L1800`). |
| 6 | `gfx_3d_texture_analysis_version` | `#L790` (`str[128]`, def `""`) | OpenGL-only `GL_VERSION` cache string paired with `gfx_3d_texture_analysis_ran` (`backend_opengl.cpp#L1794,L1801`). |
| 7 | `gfx_driver_is_blocked` | `#L804` (`int`, def `0`, `0..1`) | OpenGL driver blocklist downgrade state (`backend_opengl.cpp#L375-400`; `menus_settings_graphics.cpp#L251` explicitly restricts check to `BACKEND_TYPE_OPENGL`). |
| 8 | `gfx_quad_as_triangle` | `#L440` (`int`, def `0`, `0..1`) | Legacy OpenGL `GL_QUADS` vs triangle-pair workaround (`graphics_threaded.cpp#L858,L911,L929` gates on `!m_GLUseTrianglesAsQuad`; Vulkan unconditionally sets `m_TrianglesAsQuads = true` at `backend_vulkan.cpp#L6691`). |
| 9 | `gfx_asyncrender_old` | `#L439` (`int`, def `1`, `0..1`) | DDNet `CGraphics_Threaded` SDL render-thread pacing workaround (`client.cpp#L3459,L3491`: skips render if `!m_pGraphics->IsIdle()`). Inapplicable to Rivive's single-threaded `wgpu`/Vulkan frame submission loop. |
| 10 | `gfx_render_thread_count` | `#L802` (`int`, def `3`, `0..0`) | DDNet C++ Vulkan secondary-command-buffer worker count (`backend_vulkan.cpp#L7664-7675`). Explicitly documented in `config_variables.h#L802` as `"(note: the value can be ignored by the backend)"` and inapplicable to Rivive's single-threaded `wgpu` queue (`src/desktop/vulkan.rs`). *(Optional silent no-op only if full `settings_ddnet.cfg` import tolerance is added later.)* |

### Bucket (b): Decorative editor / Steam-Discord-updater / Windows-only / Optional non-core (`Out of scope`) — 5 settings

| # | Setting | DDNet Definition (`config_variables.h`) | Out-of-Scope Category & Primary-Source Evidence |
| --- | --- | --- | --- |
| 11 | `ed_align_quads` | `#L139` (`int`, def `1`, `0..1`) | **Decorative map editor**: toggles red alignment/snapping guides for quad layers (`editor.cpp#L1031,L1213,L1322,L1575`). |
| 12 | `ed_show_quads_rect` | `#L140` (`int`, def `0`, `0..1`) | **Decorative map editor**: draws bounding rectangle around selected quads (`editor.cpp#L1652`). |
| 13 | `steam_name` | `#L331` (`str[16]`, def `""`) | **Group 51 (Steam integration)**: stores last seen Steam profile name (`client.cpp#L1211-1231,L3313`). |
| 14 | `inp_ime_native_ui` | `#L446` (`int`, def `0`, `0..1`, `#if defined(CONF_FAMILY_WINDOWS)` at `#L445`) | **Windows-only**: toggles `SDL_IME_SHOW_UI` on Windows; non-Windows hardcodes `"1"` (`client.cpp#L5290-5294`). |
| 15 | `dbg_websockets` | `#L529` (`int`, def `0`, `0..1`, `#if defined(CONF_WEBSOCKETS)` at `#L528`) | **Non-core optional build flag**: libwebsockets notice/info log filter (`websockets.cpp#L342`). Disabled in standard Linux desktop DDNet builds; Rivive has no WebSocket transport. |

### Bucket (c): Playable Linux/Vulkan Client Settings Worth Implementing or Aliasing — 23 settings

*(Note on `exec` compatibility: `src/desktop/console/script.rs#L140-150` counts every unknown setting line in a `.cfg` file as an error and fails `exec`. Even P3 settings marked "alias" below matter if users run DDNet `.cfg` scripts.)*

#### Priority P1 — High (Direct playable gameplay, server compatibility, or visible UI parity) — 3 settings

| # | Setting | DDNet Definition (`config_variables.h`) | Primary-Source Behavior & Rivive Gap |
| --- | --- | --- | --- |
| 16 | `cl_timeout_seed` | `#L759` (`str[64]`, def `""`) | Persistent 16-char seed used to deterministically derive per-server+dummy timeout codes (`CClient::GenerateTimeoutCodes`, `client.cpp#L604-618`, `ConchainTimeoutSeed` `L4614-4620`, UI button `"New random timeout code"` at `menus_settings_ddnet.cpp#L277-280`). **Rivive gap**: `src/client/resume.rs#L40-48` generates ephemeral in-memory UUIDs (`docs/PORT.md`: *"Коды действуют только в текущем сеансе"*), so crashing/restarting Rivive loses DDNet timeout-code character recovery. |
| 17 | `ui_close_window_after_changing_setting` | `#L242` (`int`, def `1`, `0..1`) | Controls whether Call Vote closes the in-game menu after calling a server settings vote (`menus_ingame.cpp#L1020-1021`). **Rivive gap**: `src/desktop/voting.rs#L115-117` unconditionally sets `self.keys.vote_open = false`. Very small change (~5 LOC). |
| 18 | `ui_color` | `#L237` (`col`, def `0xE4A046AF`, `CFGFLAG_COLALPHA`) | Packed HSLA interface color (`menus.cpp#L704,L2434`) exposed as `"UI Color"` in Graphics settings (`menus_settings_graphics.cpp#L228`). **Rivive gap**: UI accent/panel colors are hardcoded constants (`src/desktop/ui.rs#L4-7`). |

#### Priority P2 — Medium (Linux power-user workflows, logging, automation, local-editor loop, diagnostics) — 9 settings

| # | Setting | DDNet Definition (`config_variables.h`) | Primary-Source Behavior & Rivive Context |
| --- | --- | --- | --- |
| 19 | `logfile` | `#L333` (`str[128]`, def `""`) | Opens a persistent file logger on startup (`client.cpp#L5255-5267`). Valuable for Linux desktop/Wayland/Vulkan troubleshooting and automated test diagnostics. |
| 20 | `logappend` | `#L334` (`int`, def `1`, `0..1`) | Chooses `IOFLAG_APPEND` vs `IOFLAG_WRITE` for `logfile` (`client.cpp#L5257`). Pair with `logfile`. |
| 21 | `loglevel` | `#L335` (`int`, def `0`, `-3..2`) | Sets file-logger severity filter (`-3=none .. 2=trace`; `client.cpp#L4667,L5262`). Pair with `logfile`. |
| 22 | `stdout_output_level` | `#L336` (`int`, def `0`, `-3..2`) | Sets stdout/terminal logger filter (`client.cpp#L4671-4677,L4764`). Useful for Linux CLI launches and CI scripts. |
| 23 | `console_output_level` | `#L337` (`int`, def `0`, `-3..2`) | Sets F1/F2 local/remote console output verbosity (`console.cpp#L1783-1789,L1829`). |
| 24 | `cl_input_fifo` | `#L760` (`str[128]`, def `""`) | Opens a POSIX named pipe (FIFO) on Linux to feed console commands from external scripts/tools (`client.cpp#L3320,L4640-4649`). High value for Linux automation and streaming overlays. |
| 25 | `ed_auto_map_reload` | `#L141` (`int`, def `1`, `0..1`) | On map save, automatically sends `rcon hot_reload` when rcon-authed to a local server running that map (`editor.cpp#L4777-4787`). Fits Rivive's in-scope gameplay-layer editor + local server loop (`src/desktop/editor.rs`, `src/desktop/local.rs`). |
| 26 | `debug` | `#L523` (`int`, def `0`, `0..1`) | General client debug toggle enabling extra debug HUD/prediction/skin/menu info (`client.cpp#L438`, `gameclient.cpp#L2831,L3645`, `menus.cpp#L2422`, `menus_settings_tee.cpp#L57,L410`). |
| 27 | `http_allow_insecure` | `#L538` (`int`, def `0`, `0..1`) | Allows plain `http://` in addition to `https://` for downloads (`http_curl.cpp#L77`). Matches DDNet's transport-security gate for custom/local map & skin mirrors. |

#### Priority P3 — Low (Cosmetic, Vulkan-developer diagnostics, or DDNet `.cfg` compatibility aliases) — 11 settings

| # | Setting | DDNet Definition (`config_variables.h`) | Primary-Source Behavior & Recommendation |
| --- | --- | --- | --- |
| 28 | `cl_show_welcome` | `#L145` (`int`, def `1`, `0..1`) | First-launch flag triggering language popup + default favorite communities, then cleared to `0` (`menus.cpp#L810-814`, `client.cpp#L3343-3344`). Rivive auto-detects `LANG`/`LC_ALL` (`src/desktop/prefs.rs#L24-31`); alias/persist for `.cfg` compatibility or optional first-run banner. |
| 29 | `ui_unread_news` | `#L243` (`int`, def `0`, `0..1`) | Highlights the Start-menu `News` button when new DDNet news arrives (`menus_start.cpp#L80`, `menus.cpp#L520,L771`, `client.cpp#L2639`). Alias unless a News pane is added. |
| 30 | `events` | `#L330` (`int`, def `1`, `0..1`) | Enables holiday/seasonal skin prefix (`santa` during Christmas; `skins.cpp#L675-681`). Purely cosmetic; easy to implement or alias. |
| 31 | `cl_config_version` | `#L761` (`int`, def `0`, `0..0`) | DDNet one-time config migration counter (`0 -> 1` resets legacy AntiPing defaults; `client.cpp#L5233-5242`). No-op `.cfg` alias only. |
| 32 | `cl_race_binds_set` | `#L549` (`int`, def `0`, `0..3`) | DDNet automatic migration counter (`0..3`) for populating default DDRace binds on upgrade (`binds.cpp#L312,L516-556`). Rivive ships its own default binds; no-op `.cfg` alias only. |
| 33 | `dbg_gfx` | `#L527` (`int`, def `0`, `0..4`) | Graphics validation/debug verbosity (`0..4`). **Used by DDNet's Vulkan backend** (`backend_vulkan.cpp#L67,L3577-3582,L3669,L3689,L5662,L5733`) to enable `VK_LAYER_KHRONOS_validation` and debug utils. Could map to `wgpu::InstanceFlags::VALIDATION` in `src/desktop/vulkan.rs` for developer diagnostics. |
| 34 | `dbg_http` | `#L525` (`int`, def `0`, `0..1`) | Verbose HTTP request/progress logging (`http_curl.cpp#L71,L239,L247,L456`). Developer diagnostic for map/skin/masterlist fetches. |
| 35 | `dbg_render_quad_clips` | `#L532` (`int`, def `0`, `0..1`) | Debug overlay for quad-layer clip rects (`maplayers.cpp#L71`, `render_layer.cpp#L1459`). Companion to `dbg_render_group_clips`, which Rivive already implements (`src/desktop/scene.rs#L189`). |
| 36 | `dbg_render_cluster_clips` | `#L533` (`int`, def `0`, `0..1`) | Debug overlay for quad-cluster clip rects (`maplayers.cpp#L72`, `render_layer.cpp#L1091`). Companion to `dbg_render_group_clips`. |
| 37 | `dbg_render_tile_clips` | `#L534` (`int`, def `0`, `0..1`) | Debug overlay for tile-layer clip rects (`maplayers.cpp#L73`, `render_layer.cpp#L570`). Companion to `dbg_render_group_clips`. |
| 38 | `gfx_gl_texture_lod_bias` | `#L786` (`int`, def `-500`, `-15000..15000`) | **Primary-source nuance**: despite the `gfx_gl_` prefix, DDNet's **Vulkan** backend applies it (`backend_vulkan.cpp#L6693`, `L2875`: `SamplerInfo.mipLodBias = m_GlobalTextureLodBIAS / 1000.0f`). However, Rivive currently creates all Vulkan textures with `mip_level_count: 1` (`src/desktop/vulkan.rs#L329,L384,L472,L593`), so it is a visual no-op unless mipmaps are added. Defer to P3 or alias. |

---

## 3. Audit of What Remains Open / Unverified in `docs/MENUS.md`

### 3.1 Exact Quantitative Summary of `docs/MENUS.md`

Generated by `tests/menu_inventory.py` against DDNet `81a2cb137`:

- **Total components tracked**: **20** (`menus*.cpp` + `scoreboard.cpp`)
- **Total UI widget calls**: **501** across 24 widget functions:
  - Buttons & tabs: `DoButton_Menu` (134), `DoButton_CheckBox` (85), `DoButton_MenuTab` (47), `DoButton_FontIcon` (38), `DoButtonLogic` (30), `DoButton_CheckBoxAutoVMarginAndSet` (24), `DoButton_CheckBox_Common` (6), `DoButton_Toggle` (5), `DoButton_GridHeader` (4), `DoButton_Favorite` (2), `DoButton_CheckBox_Tristate` (2), `DoButton_ColorPicker` (1), `DoBackButton` (1), `DoButton_CheckBox_Number` (1), `DoButton_PopupMenu` (1)
  - Sliders & pickers: `DoScrollbarOption` (35), `DoLine_ColorPicker` (30), `DoDropDown` (11), `DoLine_RadioMenu` (4), `DoScrollbarH` (1), `DoKeyReader` (1)
  - Text inputs: `DoClearableEditBox` (16), `DoEditBox` (15), `DoEditBox_Search` (7)
- **Static label/config visibility in the checklist**:
  - **304** calls have a literal `Localize(...)` label; **197 (39.3%)** are unlabeled (`—`) and require manual inspection of surrounding lines.
  - **179** calls reference a `g_Config` field on the call line; **322 (64.3%)** have no `g_Config` field on the call line (`—`).
- **Config-name matching (`tests/menu_inventory.py#L22-35`)**:
  - **Matched (`Имена с совпадением`)**: **215** occurrences (**193 unique** names) found in `src/desktop/settings/rows.rs`, `src/desktop/hud.rs`, `src/desktop/settings/packs.rs`, or the script's 12 hardcoded names.
  - **Unmatched (`Прочие имена`)**: **66** occurrences (**51 unique** names).

### 3.2 Breakdown of the 51 Unique `Прочие имена` (Unmatched by `menu_inventory.py`)

Cross-referencing all 51 unique `Прочие имена` against `/root/Rivive/src/desktop/` shows that **42 of 51** are **false-positive gaps** in `menu_inventory.py`'s narrow file scan, leaving only **9 genuinely absent** settings:

1. **Already wired in Rivive browser / HUD / UI panels (23 names)** — not scanned by `menu_inventory.py`:
   - `br_exclude_string`, `br_filter_connecting_players`, `br_filter_country`, `br_filter_country_index`, `br_filter_empty`, `br_filter_friends`, `br_filter_full`, `br_filter_gametype`, `br_filter_gametype_strict`, `br_filter_login`, `br_filter_pw`, `br_filter_serveraddress`, `br_filter_spectators`, `br_filter_string`, `br_filter_unfinished_map`, `br_indicate_finished`, `br_sort`, `br_sort_order`, `cl_friends_ignore_clan`, `ui_colorize_ping`, `ui_page`, `ui_server_address`, `ui_toolbox_page`.
2. **Already wired in Rivive F1 console, demo library, display/skin panels, or local server (19 names)** — some have dedicated non-`rows.rs` UI, others are console-only:
   - Demo library/player (5): `br_demo_fetch_info`, `br_demo_sort`, `br_demo_sort_order`, `cl_demo_slice_begin`, `cl_demo_slice_end`.
   - Display/GPU (5): `gfx_backend`, `gfx_gpu_name`, `gfx_screen_width`, `gfx_screen_height`, `gfx_screen_refresh_rate` (`src/desktop/settings/display.rs`, `src/desktop/console.rs`).
   - Gameplay/profile/misc (9): `cl_background_entities`, `cl_dummy`, `cl_editor`, `cl_languagefile`, `cl_skin_filter_string`, `cl_skin_prefix` (console-only), `inp_controller_guid` (console-only, no dropdown in Controls tab), `password`, `sv_solo_server` (`src/desktop/local.rs`).
3. **Genuinely absent — OpenGL-only / Out of scope (4 names)**:
   - `gfx_driver_is_blocked`, `gfx_gl_major`, `gfx_gl_minor`, `gfx_gl_patch`.
4. **Genuinely absent — In-Scope P1–P3 missing settings (5 names)**:
   - `ui_color` (P1), `ui_close_window_after_changing_setting` (P1), `debug` (P2), `cl_show_welcome` (P3), `ui_unread_news` (P3).

### 3.3 Open / Unverified Menu Control Categories (by `docs/MENUS.md` Component)

| Component(s) | Calls | Matched / Other Vars | Audit Status & Open Gaps |
| --- | ---: | ---: | --- |
| `menus_ingame_touch_controls` | 60 | 0 / 0 | **Unimplemented UI** — Full touch-button layout editor (Layout / Visibility / Behavior / File / Buttons / Settings / Preview tabs, color pickers, clipboard import/export). Rivive only loads & renders layouts (`src/desktop/touch.rs`; flagged open in `docs/PORT.md` Group 31). |
| `menus` | 73 | 11 / 9 | **Partially verified** — 42 unlabeled calls; mixes core dialogs (quit/disconnect confirm, password prompt, map-download abort, video-export modal) with unimplemented flows (first-launch welcome/language popup, tutorial join/skip popup, `Videos directory` button). |
| `menus_ingame` | 48 | 7 / 4 | **Diverged / partial** — Rivive's `src/desktop/pause.rs` uses 5 tabs (`Game`, `Players`, `Prediction`, `Camera`, `Video`) plus separate `V` (voting) and `G` (ghost) panels. Missing DDNet buttons: `Edit touch controls`, rcon `Force vote` / `Add` / `Remove` vote options, `Copy info` in Server Info, and `ui_close_window_after_changing_setting`. |
| `menus_browser` | 43 | 2 / 24 | **Mostly implemented, partially verified** — Filters/sorting/communities/favorites/friends exist in `src/desktop/ui.rs` & `browser/`. Remaining UI items to audit: per-favorite `Leak IP` tristate checkbox in browser details (console `allow_ping` exists in `favorites.rs`), `Copy info`, `Add clan`, `Start and connect to local server` shortcut, and `Countries` / `Types` filter tabs. |
| `menus_demo` | 32 | 4 / 5 | **Mostly implemented, 26 unlabeled calls** — Needs line-by-line check of transport icon buttons, speed dropdown, slice-cut modal (`Remove chat`, `Render cut to video`), `Fetch Info`, and `Demos directory`. |
| `menus_start` | 17 | 2 / 3 | **Partially diverged** — Out-of-scope buttons (`Discord`, `Update now`, `Restart`, `Download` — Group 51) vs in-scope items (`News`, `Learn`, `Tutorial`, `Website`, `Join`, `Run/Stop server`). |
| `menus_settings_appearance` | 79 | 81 / 1 | **High coverage** — Nearly 1:1 with `rows.rs` + `hud.rs` + `settings.rs` (including `Set all to Rifle`, `Reset to defaults`, `Preview +hookcoll pressed`). Open checks: nameplate live preview toggle (`cl_dummy`), `Show chat` / `Always show chat` two-checkbox split vs Rivive's `0..2` slider, and `cl_chat_width`/`cl_chat_size` coupling. |
| `menus_settings_ddnet` | 35 | 26 / 1 | **High coverage** — Open in-scope items: `"New random timeout code"` button (depends on P1 `cl_timeout_seed`), `"Use current map as background"` checkbox, and background map picker icons. Out of scope: `"Unregister protocol..."` (Windows-only, `#L291`), `"Update now"` / `"Check now"` (Group 51). |
| `menus_settings_general`, `sound`, `player`, `assets` | 44 | 44 / 0 | **High config coverage (100% var match)** — Remaining checks are behavioral/UX: `Themes directory` & `Assets directory` buttons, `Save power` toggle threshold, and `DoScrollbarOption` range/scale parity (see §3.4). |
| `menus_settings_controls` | 16 | 9 / 1 | **Partial** — Key bindings live in separate `Ctrl+F1` panel (`src/desktop/controls.rs`) rather than inline search/reset; missing controller device dropdown (`inp_controller_guid`) and axis-inversion checkbox UX parity. |
| `menus_settings_graphics` | 10 | 9 / 10 | **Partial (Vulkan-only)** — Open in-scope gap: `UI Color` picker (`ui_color`, P1). OpenGL/backend selector dropdown (`gfx_backend`, `gfx_gl_*`, `gfx_driver_is_blocked`) is **Out of scope**. |
| `menus_settings_tee` & `menus_settings_tee7` | 32 | 14 / 6 | **Implemented in separate modules, unverified line-by-line** — `menus_settings_tee` has `Random skin`, `Skin Database`, `Skins directory` (`src/desktop/settings/files.rs`), missing UI input for `cl_skin_prefix`. `menus_settings_tee7` shows `0` matches in `docs/MENUS.md` only because Rivive puts 0.7 skin UI in `src/desktop/skin/seven.rs`, not `rows.rs`. |
| `menus_settings`, `credits`, `language` | 4 | 1 / 1 | **Low remaining work** — `menus_settings` has restart-required `Restart` button (`#L145`) and shared `DoScrollbarH` (`#L395`). `menus_settings_language` is intentionally RU/EN-only (**Out of scope** for full i18n catalog). |
| `scoreboard` | 8 | 5 / 1 | **Mostly verified** — Context actions (Spectate, Friend, Mute chat/emotes) are verified in `docs/PORT.md`; 4 `DoButtonLogic` / 3 `DoButton_FontIcon` calls remain to cross-check for full click parity. |

### 3.4 Concrete Range, Slider-Scale, and Default Discrepancies (Primary-Source Diff)

Comparing all 35 `DoScrollbarOption` calls in DDNet `menus_settings_*.cpp` and `config_variables.h` against `src/desktop/settings/rows.rs`, `src/desktop/settings/options.rs`, and `src/desktop/hud.rs`:

1. **Hard config range discrepancies**:
   - `cl_replay_length`: DDNet `config_variables.h#L661` sets `min=10, max=0` (unbounded upper limit in console; UI slider `10..600` with `SCROLLBAR_OPTION_NOCLAMPVALUE` at `menus_settings_ddnet.cpp#L64`). Rivive clamps both slider and console/prefs to `10..600` (`src/desktop/settings/rows.rs#L316`, `src/desktop/prefs.rs#L194`).
   - `gfx_screen_width`, `gfx_screen_height`, `gfx_screen_refresh_rate`: DDNet `config_variables.h#L417-419` uses `min=0, max=0` (unbounded); Rivive safely bounds to `0..65535` and `0..2000` (`src/desktop/settings/options.rs#L121-123`).
   - All other numeric settings in `rows.rs` and `hud.rs` match DDNet's `config_variables.h` `[min, max]` bounds exactly.
2. **UI slider range / scale discrepancies (7 sliders)**:
   - `cl_refresh_rate` (`menus_settings_general.cpp#L95`) and `gfx_refresh_rate` (`menus_settings_graphics.cpp#L224`): DDNet sliders cover `10..1000` with `SCROLLBAR_OPTION_INFINITE | SCROLLBAR_OPTION_NOCLAMPVALUE` (`0` = unlimited at the right edge; higher console values up to `10000` preserved). Rivive (`rows.rs#L45,L244`) maps the full `0..10000` linearly across a 164px track (~61 Hz/px), making dragging imprecise (though clicking the numeric readout allows exact typing).
   - `cl_auto_demo_max`, `cl_auto_screenshot_max`, `cl_auto_statboard_screenshot_max`, `cl_auto_csv_max` (`menus_settings_general.cpp#L159,L168,L182,L196`): DDNet uses `1..1000` with `SCROLLBAR_OPTION_INFINITE` (`0` = ∞ at the right edge); Rivive uses linear `0..1000` (`0` = unlimited at the left edge).
   - `cl_chat_width` (`menus_settings_appearance.cpp#L189` vs `config_variables.h#L751`): DDNet's slider spans `120..400` and dynamically calls `EnsureCoherentFontSize()`/`EnsureCoherentWidth()` with `cl_chat_size`; Rivive uses `140..400` independently (`rows.rs#L155`).
   - *(Logarithmic scales match: `inp_mousesens`, `ui_mousesens`, `inp_controller_sens`, `ui_controller_sens` use `CLogarithmicScrollbarScale(25)` capped at `500%` on the slider while allowing up to `100000` by text/console, and all 5 `snd_*volume` sliders use the same log scale, tested in `src/desktop/settings/rows.rs#L365-389`.)*
3. **Default-value differences on Linux (6 settings)** (worth checking for `reset` / fresh-profile parity):
   - `cl_sub_tick_aiming`: Rivive `1` vs DDNet `0` (`options.rs#L70` vs `config_variables.h#L28`).
   - `cl_refresh_rate_inactive`: Rivive `60` vs DDNet `120` (`options.rs#L118` vs `config_variables.h#L342`).
   - `gfx_fullscreen`: Rivive `0` (windowed) vs DDNet `1` on Linux (`options.rs#L120` vs `config_variables.h#L424`, `!CONF_PLATFORM_MACOS && !CONF_PLATFORM_EMSCRIPTEN`). *(Note: `gfx_borderless` is `0` on both Linux DDNet `#L422` and Rivive `#L131`.)*
   - `cl_showfps`: Rivive `1` vs DDNet `0` (`hud.rs#L115` vs `config_variables.h#L98`).
   - `cl_show_votes_after_voting`: Rivive `1` vs DDNet `0` (`hud.rs#L133` vs `config_variables.h#L96`).
   - `cl_video_showhud`: Rivive `1` vs DDNet `0` (`hud.rs#L147` vs `config_variables.h#L311`).
