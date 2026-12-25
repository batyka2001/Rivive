# Domain docs

This guide explains how engineering skills use this repository's domain documentation when exploring the codebase.

## Before exploring, read these

- Read `GLOSSARY.md` at the repository root.
- If `GLOSSARY-MAP.md` exists at the repository root, read each context glossary it points to for the current topic.
- Read any architecture decision records under `docs/adr/` that touch the area you plan to change. In multi-context repositories, check `src/<context>/docs/adr/` for context-scoped decisions too.

If any of these files are absent, proceed silently without flagging their absence or suggesting to create them upfront. The `/domain-modeling` skill, which `/grill-with-docs` and `/improve-codebase-architecture` call, creates them lazily when terms or decisions resolve.

## File structure

A single-context repository uses this layout:

```text
/
├── GLOSSARY.md
├── docs/adr/
│   ├── 0001-event-sourced-orders.md
│   └── 0002-postgres-for-write-model.md
└── src/
```

## Use the glossary's vocabulary

When your output names a domain concept, such as in an issue title, refactor proposal, hypothesis, or test name, use the term defined in `GLOSSARY.md`. Do not drift to synonyms the glossary tells you to avoid.

If the concept you need is missing from the glossary, either you invented language the project does not use, or the glossary has a real gap to note for `/domain-modeling`.

## Flag ADR conflicts

If your output contradicts an existing ADR, state the conflict explicitly rather than overriding it silently:

> _Contradicts ADR-0007 on event-sourced orders, worth reopening because..._
