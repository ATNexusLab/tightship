+++
name = "workflow"
description = "Use when a command starts or ends, or when unsure what comes next: the order of the commands by situation, what each one needs first, and its Next line."
+++

# Workflow

The workflow has no single order: the situation picks the sequence. Each command checks at its start that
what it reads exists, and ends by naming the next step.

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
| Prepare the repository | `{{command:bootstrap}}` | `AGENTS.md`, project skills, the Project, `docs/README.md` and the site, the editor |

## Entry check and next step, per command

| Command | Needs before it starts | Next, by what the repository has |
| --- | --- | --- |
| `{{command:requirements}}` | nothing; on a repository with no `docs/`, it asks the docs' language first | no `gates` project skill → `{{command:bootstrap}}`; no `system/` or `presentation/` → `{{command:docs}}`; a change → `{{command:sprint}} plan` |
| `{{command:bootstrap}}` | nothing | no SRS → `{{command:requirements}}`; otherwise → `{{command:docs}}` |
| `{{command:docs}}` | `docs/README.md` (`{{command:bootstrap}} site`); for `presentation`, the SRS (`{{command:requirements}}`) | no `product/roadmap/` or no sprint running → `{{command:sprint}} plan`; otherwise the work in progress |
| `{{command:sprint}}` | a Project with the six-option Status, a `Sprint` iteration field, and an `Estimate` number field (`{{command:bootstrap}} project`); the SRS (`{{command:requirements}}`) | the sprint's first item: `{{command:spec}}` when it is a feature with no closed spec, otherwise `{{skill:grilling}}` |
| `{{command:spec}}` | the SRS, when the feature cites requirements (`{{command:requirements}}`) | `{{command:epic}}` |
| `{{command:epic}}` | a closed spec (`{{command:spec}}`) | `{{skill:grilling}}` on the first issue |
| `{{command:closeout}}` | stated in the command itself | the user reads the diff; then the sprint's next item |

**Entry check.** When something a command needs is missing, say what it is and the command that creates it,
and ask whether to go on before writing anything.

**Next line.** A command's report ends with one line: `Next: <command or skill> — <why, in one clause>`. When
two conditions of its Next cell hold, name the first one and why. The next step is named, never started:
no command runs the next one by itself. `{{command:docs}}` run by `{{command:closeout}}` is not a next step: it
is part of the delivery being closed. The same holds for `{{command:sync}}` inside `{{command:handoff}}`.

**Who starts it.** The agent can start `{{command:audit}}`, `{{command:spec}}`, `{{command:closeout}}`,
`{{command:docs}}`, and `{{command:sync}}`, the last one only as its text says. Only the user starts the
others: the agent reports why one is needed and names it.

## At any time

These are not steps of a sequence:

- `{{command:audit}}` — a path or the working diff, for security, performance, architecture, and
  maintainability.
- `{{command:pr-review}}` — someone else's pull request.
- `{{command:handoff}}` — moving the work to another session, machine, or harness.
- `{{command:sync}}` — the memory vault and its remote.
- `{{command:share}}` — the presentation docs as a file to send.

When the adopter asks what comes next outside a command, read the repository's state and answer with the
row of the first table it matches.
