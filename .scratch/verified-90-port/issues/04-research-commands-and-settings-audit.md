# 04: Research missing console commands and 38 settings from INTERFACES.md

Type: research
Status: resolved
Blocked by: None

## Question

Inspect `docs/INTERFACES.md`, `docs/MENUS.md`, `src/desktop/console.rs`, and DDNet 20.4 (`81a2cb137`) to produce a complete classification:

1. Exact behavior and relevance to **In-Scope Core** of the 3 missing console commands: `benchmark_quit`, `dbg_lognetwork`, and `leak_ip_address_to_all_servers`.
2. Full categorization of all 38 missing setting names from `docs/INTERFACES.md` into:
   - OpenGL-only / inapplicable to Vulkan (`Out of scope`),
   - Decorative map editor / full i18n / Steam-Discord-updater (`Out of scope`),
   - Playable Linux/Vulkan client settings actually worth implementing or aliasing.
3. Summary of what remains open in the `docs/MENUS.md` button/range audit.

## Answer

Full cited report: [`04-commands-and-settings-audit.md`](../research/04-commands-and-settings-audit.md).

- **3 missing commands**: `leak_ip_address_to_all_servers` is P2 playable-browser parity; `benchmark_quit` and `dbg_lognetwork` are developer-only (P3/optional).
- **38 missing settings**: 10 OpenGL/Vulkan-inapplicable (`Out of scope`), 5 decorative editor / Steam / Windows / websockets (`Out of scope`), and 23 playable Linux/Vulkan candidates — **3 P1** (`cl_timeout_seed`, `ui_close_window_after_changing_setting`, `ui_color`), **9 P2** (logging, `cl_input_fifo`, `ed_auto_map_reload`, `debug`, `http_allow_insecure`), **11 P3** (cosmetic/migration/debug).
- **`docs/MENUS.md` audit**: 42 of 51 `Прочие имена` are already implemented (inventory script false positives), 4 are OpenGL-only, and only 5 are genuinely missing in-scope settings; biggest unverified UI clusters are touch layout editor (60 calls), modal popups (73), ingame menu rcon vote controls (48), and browser actions (43), plus 7 slider track/infinity mismatches (`cl_refresh_rate`, `gfx_refresh_rate`, 4× `cl_auto_*_max`, `cl_chat_width`) and 6 Linux default diffs.

