+++
name = "requirements"
description = "Decide what the product must be: business processes, permissions, and the versioned SRS, from kickoff to each change"
argument-hint = "[a change to make, a change-request issue number, or nothing for kickoff]"
invocation = "user"
+++

Run requirements engineering on `docs/product/requirements/` (and `docs/product/processes/`, when the
project has business processes) for: {{capability:arguments}}

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: with no `gates` project
skill, `{{command:bootstrap}}`; with no `system/` or `presentation/`, `{{command:docs}}`; after a change,
`{{command:sprint}} plan`. When two conditions hold, name the first one and why. The next step is named,
never started: no command runs the next one by itself.

The method — phases, SRS template, requirement IDs and attributes, `permissions.md`, the quality checklist,
versioning, and change control — is the `{{skill:requirements-engineering}}` skill. Load it and
`{{skill:project-docs}}` (for `processes.md` and `folder-names.md`) with {{capability:skill-tool}} first;
load `{{skill:diagrams}}` with {{capability:skill-tool}} whenever drawing or reviewing a BPMN diagram or a
decision table. This command only picks the path, with me as the stakeholder.

## Kickoff — `docs/product/requirements/` does not exist

Read [`kickoff.md`](requirements/kickoff.md) and follow it.

## Change — the SRS exists

Run the skill's Change control. The request comes from {{capability:arguments}} or a `requirement-change`
issue; without an issue, open one first, per `{{skill:project-host}}`, loaded with
{{capability:skill-tool}}. Show me the impact analysis — including affected pages in
`docs/product/processes/` and `permissions.md` — before editing, and apply it only with my approval: a
changed requirement keeps its ID, and a new one takes the next free ID in its group. Then run the skill's
Validation.

## Rules

- When a `{{command:spec}}` records an answer to an Open question under `System impact`, the feature's PR
  deletes that question and never reuses its number.
- Do not write code from this command.

## Output

```text
Requirements:
- Version:     [old → new, and why that bump]
- Changed:     [IDs added / changed / retired]
- Processes:   [pages added or updated / none — one line in product/README.md]
- Permissions: [permissions.md updated / single role — one line in requirements/README.md / unchanged]
- Impact:      [epics, specs, code affected / none]
- Checklist:   [passed / what failed and was fixed]
- Open:        [questions still open / none]
- Request:     [#issue / kickoff]
- Next:        [<command or skill> — why]
```
