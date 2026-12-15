+++
name = "spec"
description = "Write and close a lean feature spec before code, ready to implement or publish to GitHub"
argument-hint = "[the feature to spec, or a path to a draft spec to continue]"
+++

Produce the design document before any implementation, for: {{capability:arguments}}

Load `{{skill:workflow}}` with {{capability:skill-tool}} and run its entry check for this command before
anything else; the report ends with its `Next:` line.

This command designs and closes the spec; it does not write code. Load `{{skill:spec-writing}}` with
{{capability:skill-tool}} first, and read its `templates.md`.

## 1. Read what the repository already has

Find every fact the repository can answer before asking the user a single question:

- Relevant source code, `AGENTS.md`, and open issues (when the repository uses GitHub) to avoid duplicating
  existing work or asking facts the code already states.
- Existing specs under `docs/specs/` — match their folder layout (`docs/specs/<slug>.md` by default, or
  `docs/specs/<epic>/<feature>.md` if the repository already groups specs by folder) and doc language.
- When present in the repository: `docs/product/requirements/` (relevant requirement IDs, `permissions.md`,
  `open-questions.md`), `docs/product/roadmap/`, `docs/system/architecture/`, and `docs/system/data-model/`.

Do not block when a repository has no SRS, roadmap, sprint, or open issue yet, and do not cut a git
branch just to write a spec. If the feature contradicts an existing SRS requirement, stop and flag the
conflict before continuing.

## 2. Grill the decisions

Load `{{skill:grilling}}` with {{capability:skill-tool}} and settle every decision that shapes behavior,
contracts, permissions, boundaries, or failure paths — one question at a time.

Once structural decisions are settled, group routine values (numeric limits, status codes, exact user-facing
or contract-critical messages) into one table to confirm in a single pass. Ask only what applies to this
feature: skip UI fields for a CLI, skip HTTP errors for a pure refactor.

## 3. Write the spec and agree on the execution plan

Draft the spec using the modular template in `templates.md`, in the repository's doc language. Include only
the optional blocks this feature needs — never add `N/A` sections. Every value in the spec traces to the
codebase or to something the user confirmed.

Record any changes needed in global docs (`docs/system/`, diagrams, `permissions.md`, `open-questions.md`)
under `System impact` so the implementation PR and `{{command:closeout}}` apply them when the code lands. Do
not edit global docs or redraw diagrams from this command.

Walk the user through the `Execution plan` before closing:

- Default to **1 issue** (no sub-issues) whenever the feature fits in one cohesive review.
- Propose sub-issues only on a real size or delivery boundary, in the fewest cuts possible.
- Verify that the steps run in strict linear build order (`1 → 2 → 3 → …`), with a green build at each step
  and shared foundations placed first.

## 4. Close the spec — and optionally publish

Run the closed-spec gate from `{{skill:spec-writing}}` line by line. If anything is still open, name it and
resolve it before closing.

When the gate passes:

1. Load `{{skill:prose-editing}}` with {{capability:skill-tool}} and pass the spec text through it.
2. Set `Status` to `closed`.
3. Stop with the closed spec on disk; publishing it to GitHub is `{{command:epic}}`'s, named in the `Next:`
   line.

## Also handles — ADR

For an architectural decision (requested directly or emerging during a spec), write it with the ADR template
in `{{skill:spec-writing}}` under `docs/decisions/NNNN-<slug>.md` and update `docs/decisions/README.md`.
