# Rivive

Rivive is a standalone Rust and Vulkan client for DDNet and Teeworlds 0.6 and 0.7 servers, ported against DDNet 20.4 at revision `81a2cb137`.

## Language

### Port progress

**Registry Group.** One of the 56 functional areas tracked in `docs/CLIENT.md` against DDNet 20.4. Avoid: feature bucket, module group.

**In-Scope Core.** The subset of Registry Groups targeted for the Linux and Vulkan playable client milestone. It excludes out-of-scope groups for Steam, Discord, the updater, decorative map editor tools, the full multi-language catalog, OpenGL-only settings, and Windows parity. Avoid: MVP, main port.

**Verified Group.** A Registry Group whose end-to-end behavior is confirmed against DDNet or Teeworlds through automated tests or a documented, reproducible manual verification scenario with no open blockers. Avoid: done group, 100% ported, covered.

**Partial Group.** A Registry Group with working functionality that still has unverified scenarios, missing sub-features, or unclosed protocol or behavior gaps against DDNet 20.4. Avoid: WIP, half-ported.

### Client and protocol

**Dummy.** The secondary client connection managed alongside the primary player on the same server, with independent input, hook and copy controls, and shared transitions. Avoid: second player, alt, bot.

**Demo Extension.** Optional Rivive-only metadata embedded inside a 0.6 demo file, such as match state or millisecond checkpoint diffs. Rivive restores this metadata on playback, legacy 0.6 readers ignore it safely, and the client never sends it over live network play. Avoid: custom packet, 0.6 hack.
