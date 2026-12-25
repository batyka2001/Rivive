# Wayfinder Map: Verified 90% Linux/Vulkan Port

## Destination

Reach a playable Linux/Vulkan DDNet 0.6/0.7 client where **≥ 90% of all In-Scope Core Registry Groups** in `docs/CLIENT.md` are promoted to **Verified Group** status (as defined in `GLOSSARY.md`), handing off each clarified area to `/to-spec` → `/to-tickets` → `/implement-spec`.

## Notes

- **Domain**: Rivive (Rust + Vulkan DDNet/Teeworlds 0.6/0.7 client, ported against DDNet 20.4 `81a2cb137`).
- **Standing skills**: Consult `GLOSSARY.md` (`domain-modeling`) and `grilling` on every HITL ticket; use `research` for AFK primary-source tickets.
- **Mode**: Plan decisions, not code. Once a cluster of decisions clears, hand off to `/to-spec`.
- **Tracker**: Local markdown under `.scratch/verified-90-port/` (GitHub Issues are disabled on `batyka2001/Rivive`).

## Decisions so far

<!-- index: one line per resolved ticket, gist + link -->

- Destination & scope boundary settled in charting session (2026-12-25): target is ≥ 90% **Verified Groups** across **In-Scope Core** on Linux/Vulkan; canonical terms recorded in [`GLOSSARY.md`](../../GLOSSARY.md).
- [02: Research DDNet checksum protocol and 0.7 Sv_ServerSettings/Sv_GameMsg gaps](./issues/02-research-protocol-checksum-and-07.md): `NETMSG_CHECKSUM_*` (C++ antibot attestation) and `MyOwn*` are dead/impossible in Rust; surfaced 6 concrete 0.7 `Sv_KillMsg`/`Sv_ServerSettings`/Dummy gaps ([notes](./research/02-protocol-checksum-and-07.md)).
- [03: Research AntiPing prediction horizon, teleport/turret ambiguity, and CFlow](./issues/03-research-antiping-and-cflow.md): `CFlow` is dead upstream and teleporters/turrets have no parity gap; real gaps are 25-tick vs 50–65-tick horizon, particle foreground z-order, and `ReconstructSmokeTrail` ([notes](./research/03-antiping-and-cflow.md)).
- [04: Research missing console commands and 38 settings from INTERFACES.md](./issues/04-research-commands-and-settings-audit.md): 15/38 settings are out-of-scope, 3 are P1 (`cl_timeout_seed`, `ui_color`, `ui_close_window_after_changing_setting`), `leak_ip_address_to_all_servers` is P2, and 42/51 `MENUS.md` gaps are false positives ([notes](./research/04-commands-and-settings-audit.md)).

## Not yet specified

- Wave ordering and grouping of the remaining **Partial Groups** (browser/social groups 12–16, input/touch/gamepad 30–31, camera/HUD/chat/votes/stats 32–40, audio/profiles/demos/ghosts/MP4/screenshots 42–48, local server & notifications 50, 52–56, plus asset/skin/display edge cases from `docs/PORT.md`): graduates into concrete tickets once [01: Define In-Scope Core cutoff and Verified Group criteria](./issues/01-in-scope-registry-cutoff.md) locks the exact denominator and verification bar.
- Engineering environment guardrails (CI / clippy / test hooks via `/retro`) to prevent regressions once `/implement-spec` waves begin.

## Out of scope

- **Group 51 (Auto-updater, Steam & Discord integrations)**: ruled out of scope for the 90% Linux/Vulkan playable client milestone.
- **Decorative map editor tools**: decorative layers, quads, envelopes, map resources, and UI placement of sound sources (existing gameplay layer editing stays as-is).
- **Full DDNet i18n catalog & OpenGL-only settings**: keep RU/EN localization; exclude OpenGL settings inapplicable to the Vulkan backend.
- **Windows build & cross-platform parity**: deferred to a separate follow-up effort after the Linux/Vulkan milestone.
