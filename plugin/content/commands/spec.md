+++
name = "spec"
description = "Write and close a lean feature spec before code, ready to implement or publish to the project host"
argument-hint = "[the feature to spec, or a path to a draft spec to continue]"
+++

Produce the design document before any implementation, for: {{capability:arguments}}

Before anything else, when the feature cites requirements, check that the SRS exists
(`{{command:requirements}}` creates it). When something is missing, say what it is and the command that creates
it, and ask whether to go on before writing anything.

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: `{{command:epic}}`. The
next step is named, never started: no command runs the next one by itself.

This command designs and closes the spec; it does not write code. Load `{{skill:spec-writing}}` with
{{capability:skill-tool}} first, and read its `templates.md`.

## 1. Read what the repository already has

Find every fact the repository can answer before asking the user a single question:

- Relevant source code, `AGENTS.md`, and open issues (via `{{skill:project-host}}`, when the repository uses
  one) to avoid duplicating existing work.
- Existing specs under `docs/specs/` — match their folder layout, as `{{skill:spec-writing}}` places them, and
  doc language.
- When present in the repository: `docs/product/requirements/` (relevant requirement IDs, `permissions.md`,
  `open-questions.md`), `docs/product/roadmap/`, `docs/system/architecture/`, and `docs/system/data-model/`.

Do not block when a repository has no SRS, roadmap, sprint, or open issue yet, and do not cut a git
branch just to write a spec. If the feature contradicts an existing SRS requirement, stop and flag the
conflict before continuing.

## 2. Grill the decisions

Load `{{skill:grilling}}` with {{capability:skill-tool}} and settle every decision that shapes behavior,
contracts, permissions, boundaries, or failure paths — one question at a time. Ask only what applies to this
feature: skip UI fields for a CLI, skip HTTP errors for a pure refactor.

## 3. Write the spec and agree on the execution plan

Draft the spec using the modular template in `templates.md`, in the repository's doc language. Include only
the optional blocks this feature needs — never add `N/A` sections. Every value in the spec traces to the
codebase or to something the user confirmed.

Record any changes needed in global docs (`docs/system/`, diagrams, `permissions.md`, `open-questions.md`)
under `System impact` so the implementation PR and `{{command:closeout}}` apply them when the code lands. Do
not edit global docs or redraw diagrams from this command.

Walk the user through the `Execution plan` before closing, against `templates.md`'s "Writing the execution
plan".

## 4. Close the spec — and optionally publish

Run the closed-spec gate from `{{skill:spec-writing}}` line by line. If anything is still open, name it and
resolve it before closing.

When the gate passes:

1. Load `{{skill:prose-editing}}` with {{capability:skill-tool}} and pass the spec text through it.
2. Set `Status` to `closed`.
3. Stop with the closed spec on disk; publishing it to the project host is `{{command:epic}}`'s, named in
   the `Next:` line.

## Also handles — ADR

For an architectural decision (requested directly or emerging during a spec), write it with the ADR template
in `{{skill:spec-writing}}` under `docs/decisions/NNNN-<slug>.md` and update `docs/decisions/README.md`.
