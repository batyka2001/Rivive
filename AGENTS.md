# Rivive

Standalone Rust (edition 2024) and Vulkan client for DDNet and Teeworlds 0.6/0.7 servers, ported against pinned DDNet 20.4 (`81a2cb137033e75048ef3427432bc381720f6766`).

## Context pointers

Read these on demand when your task enters the matching branch:

- **Domain vocabulary and ADRs.** Read `GLOSSARY.md` before exploring, naming concepts, or drafting issues and PRs, and check `docs/adr/` when changing architecture. Single-context repository; files grow lazily via `/domain-modeling`. See `docs/agents/domain.md`.
- **Issue tracker.** Read `docs/agents/issue-tracker.md` when filing, claiming, updating, or resolving tickets, specs, or `/wayfinder` maps. Issues live as local Markdown files under `.scratch/<feature>/` because GitHub Issues are disabled on `kineltim/Rivive`.
- **Triage labels.** Read `docs/agents/triage-labels.md` when assigning or filtering triage states (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`).
- **Build, architecture, and test suites.** Read `docs/DEVELOPMENT.md` when changing Linux dependencies, running `DDNet-Server` integration tests, or running `tests/*_gui.sh` scenarios.
- **Port parity and gaps.** Read `docs/PORT.md` and `docs/REMAINING.md` when scoping DDNet 20.4 parity work, and record newly verified behavior in `docs/PORT-LOG.md`.
- **Documentation index and registry scripts.** Read `docs/README.md` when updating user guides or regenerating tracked registries.

## Repository invariants

- **Dual feature target.** Keep everything outside `src/desktop/` compiling under both default (`desktop`) and headless (`--no-default-features`) builds.
- **Generated registries.** Six files under `docs/` (`CLIENT.md`, `INTERFACES.md`, `BINDINGS.md`, `MENUS.md`, `PROTOCOL.md`, `WORLD.md`) are generated and checked in CI against DDNet `81a2cb137` and live source line numbers. Regenerate them with their scripts from `docs/README.md` whenever you add commands, settings, protocol extensions, or world effects, or shift referenced line numbers.
- **Handwritten documentation.** Keep `docs/PORT.md` Registry Group names and statuses verbatim with `docs/CLIENT.md`. Write handwritten Markdown using straight ASCII quotes, `**Label.**` lead-ins, and plain punctuation rather than em/en dashes, arrows, middots, or bold-colon labels.
- **Demo Extensions.** Keep Rivive-only 0.6 demo metadata (`Demo Extension` in `GLOSSARY.md`) confined to demo recording, playback, and export so live network packets stay wire-compatible.

## Verification

Run both desktop and headless Rust gates (matching `.github/workflows/ci.yml`):

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --no-default-features --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
```

When touching commands, settings, protocol extensions, world effects, `DDNet-Server` behavior, or rendering, run the matching inventory scripts (`tests/*_inventory.py`, `tests/*_reference.py`, `original_console_inventory`) and integration jobs defined in `.github/workflows/ci.yml`.
