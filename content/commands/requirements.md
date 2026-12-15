+++
name = "requirements"
description = "Decide what the product must be: business processes, permissions, and the versioned SRS, from kickoff to each change"
argument-hint = "[a change to make, a change-request issue number, or nothing for kickoff]"
invocation = "user"
+++

Run requirements engineering on `docs/product/requirements/` (and `docs/product/processes/`, when the
project has business processes) for: {{capability:arguments}}

Load `{{skill:workflow}}` with {{capability:skill-tool}} and run its entry check for this command before
anything else; the report ends with its `Next:` line.

The method — phases, SRS template, requirement IDs and attributes, `permissions.md`, the quality checklist,
versioning, and change control — is the `{{skill:requirements-engineering}}` skill. Load it and
`{{skill:project-docs}}` (for `processes.md` and `folder-names.md`) with {{capability:skill-tool}} first;
load `{{skill:diagrams}}` with {{capability:skill-tool}} whenever drawing or reviewing a BPMN diagram or a
decision table. This command only picks the path, with me as the stakeholder.

## Kickoff — `docs/product/requirements/` does not exist

Run the skill's process, one phase at a time. Read the repo and any existing docs before asking me about
the problem, stakeholders, business processes, scope, needs, and constraints, and never invent an answer:
an undecided item goes to Open questions.

0. **Language — only when `docs/` does not exist.** Ask word for word: "Docs in \<language\>. Confirm, or
   say what changes.", starting from the chat's language. When it is not English, propose the folder names
   by `folder-names.md` and confirm them. Write `docs/README.md` with `folders` in its front matter, so every
   path below takes its confirmed name; `{{command:bootstrap}}`'s `site` area completes that file and does
   not ask again.
1. Check whether work passes from one person or role to another. When it does, write one page per process
   under `docs/product/processes/` (`processes.md` in `{{skill:project-docs}}`) with its BPMN diagram,
   and link each page to the requirements it produces. When no one hands work to anyone, do not create
   `docs/product/processes/`, and write one line in `docs/product/README.md` saying why.
2. Show me the conflicts, duplicates, and dependencies Analysis finds, and settle them before writing.
   Write each area's plain-language summary, one-text requirements in the glossary's words (no field
   types, error codes, or calls between parts), and `permissions.md` when there is more than one role
   (otherwise one line in `docs/product/requirements/README.md`).
3. Start the SRS at version `1.0.0`, every requirement `proposed`. Validation fixes what fails, then walks
   me through it; what I confirm becomes `approved`.

## Change — the SRS exists

Run the skill's Change control. The request comes from {{capability:arguments}} or a `requirement-change`
issue; without an issue, open one first. Show me the impact analysis — including affected pages in
`docs/product/processes/` and `permissions.md` — before editing, and apply it only with my approval: a
changed requirement keeps its ID, a new one takes the next free ID in its group, and existing requirements
move to the current order and vocabulary only when touched, never in bulk. Then run the skill's Validation.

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
