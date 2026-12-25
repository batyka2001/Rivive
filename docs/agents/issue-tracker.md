# Local Markdown issue tracker

Issues and specifications for this repository live as Markdown files in `.scratch/`. GitHub Issues are currently disabled on `batyka2001/Rivive`, and this file can switch to the GitHub template if they are enabled later.

## Conventions

- Store one feature per directory at `.scratch/<feature-slug>/`.
- Store the specification at `.scratch/<feature-slug>/spec.md`.
- Store each implementation issue as its own file at `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`, rather than combining tickets in one file.
- Record triage state on a `Status:` line near the top of each issue file using the role strings from `triage-labels.md`.
- Append comments and conversation history to the bottom of the file under a `## Comments` heading.

## When a skill says "publish to the issue tracker"

Create a new file under `.scratch/<feature-slug>/`, creating the directory if needed.

## When a skill says "fetch the relevant ticket"

Read the file at the referenced path. The user normally passes the path or the issue number directly.

## Wayfinding operations

The `/wayfinder` skill uses a map file and one child file per ticket.

- **Map.** Stored at `.scratch/<effort>/map.md` with the Notes, Decisions so far, and Fog body.
- **Child ticket.** Stored at `.scratch/<effort>/issues/NN-<slug>.md`, numbered from `01`, with the question in the body. A `Type:` line records `research`, `prototype`, `grilling`, or `task`, and a `Status:` line records `claimed` or `resolved`.
- **Blocking.** Recorded on a `Blocked by: NN, NN` line near the top. A ticket is unblocked once every listed file has status `resolved`.
- **Frontier.** Determined by scanning `.scratch/<effort>/issues/` for open, unblocked, unclaimed files, where the lowest number wins.
- **Claim.** Set `Status: claimed` and save before starting work.
- **Resolve.** Append the answer under an `## Answer` heading, set `Status: resolved`, and add a short summary and link under the `## Decisions so far` heading in `map.md`.
