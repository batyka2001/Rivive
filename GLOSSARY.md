# Rivive

Standalone Rust + Vulkan client for DDNet and Teeworlds 0.6/0.7 servers, ported against DDNet 20.4 (`81a2cb137`).

## Language

### Port Progress

**Registry Group**:
One of the 56 functional areas tracked in `docs/CLIENT.md` against DDNet 20.4.
_Avoid_: Feature bucket, module group

**In-Scope Core**:
The subset of **Registry Groups** targeted for the Linux/Vulkan playable client milestone, excluding out-of-scope groups (Steam/Discord/updater, decorative map editor tools, full multi-language catalog, OpenGL-only settings, and Windows parity).
_Avoid_: MVP, main port

**Verified Group**:
A **Registry Group** whose end-to-end behavior is confirmed against DDNet or Teeworlds via automated tests or a documented, reproducible manual verification scenario with no open blockers.
_Avoid_: Done group, 100% ported, covered

**Partial Group**:
A **Registry Group** with working functionality that still has unverified scenarios, missing sub-features, or unclosed protocol/behavior gaps against DDNet 20.4.
_Avoid_: WIP, half-ported

### Client & Protocol

**Dummy**:
The secondary client connection managed alongside the primary player on the same server, with independent input, hook/copy controls, and shared transitions.
_Avoid_: Second player, alt, bot

**Demo Extension**:
Optional Rivive-only metadata embedded inside a 0.6 demo file (such as match state or millisecond checkpoint diffs) that Rivive restores on playback while remaining safe for legacy 0.6 readers to ignore and never sent over live network play.
_Avoid_: Custom packet, 0.6 hack
