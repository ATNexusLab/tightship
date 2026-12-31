+++
name = "workflow"
description = "Use when unsure what comes next: the order of the commands by situation, and which command owns each doc."
+++

# Workflow

The workflow has no single order: the situation picks the sequence. Each command checks at its start that
what it reads exists, and ends by naming the next step; both are in the command itself.

## Sequences by situation

| Situation | Sequence |
| --- | --- |
| A new project, with no code | `{{command:requirements}}` → `{{command:bootstrap}}` → `{{command:docs}}` → `{{command:sprint}} plan` |
| A repository with code, not on the workflow | `{{command:bootstrap}}` → `{{command:requirements}}` → `{{command:docs}}` → `{{command:sprint}} plan` |
| A feature of the sprint | `{{command:spec}}` → `{{command:epic}}` → `{{skill:grilling}}` on each issue → `{{skill:delivery}}` |
| A fix or an adjustment | `{{skill:grilling}}` → `{{skill:delivery}}`; an edit judged at a glance skips the grilling |
| A requirement changes | `{{command:requirements}}` with a `requirement-change` issue → `{{command:sprint}} plan` decides when it enters |
| The sprint ends | `{{command:sprint}} close`, which runs the next `plan` |
| A doc no longer matches what it describes | `{{command:docs}}` with its group |

`{{command:epic}}` publishes the spec as one issue, or as an epic with sub-issues when the spec splits.
`{{command:closeout}}` runs inside `{{skill:delivery}}`, which ends in the diff; the commit and the PR come when
the user asks for them.

## Who owns each doc

Each doc belongs to the command whose work produces its facts:

| The work | Command | Writes |
| --- | --- | --- |
| Decide what the product must be | `{{command:requirements}}` | `product/requirements/`, `product/processes/` |
| Plan | `{{command:sprint}}` | `product/roadmap/` |
| Specify a feature or a decision | `{{command:spec}}` | `specs/`, `decisions/` |
| Describe what exists | `{{command:docs}}` | `system/`, `presentation/`, `product/design/`, `guides/` |
| Prepare the repository | `{{command:bootstrap}}` | `AGENTS.md`, project skills, the project host setup, `docs/README.md` and the site, the editor |

## Who starts a command

The agent can start `{{command:audit}}`, `{{command:spec}}`, `{{command:closeout}}`,
`{{command:docs}}`, and `{{command:sync}}`, the last one only as its text says. Only the user starts the
others: the agent reports why one is needed and names it.

## At any time

These are not steps of a sequence:

- `{{command:audit}}` — a path or the working diff, for security, performance, architecture, and
  maintainability.
- `{{command:pr-review}}` — someone else's pull or merge request.
- `{{command:handoff}}` — moving the work to another session, machine, or harness.
- `{{command:sync}}` — the memory vault and its remote.
- `{{command:share}}` — the presentation docs as a file to send.

When the adopter asks what comes next outside a command, read the repository's state and answer with the
row of the first table it matches.
