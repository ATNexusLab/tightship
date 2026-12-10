+++
name = "requirements"
description = "Elicit, change, or validate the project's requirements (docs/product/requirements/, a versioned SRS)"
argument-hint = "[a change to make, a change-request issue number, or nothing for kickoff]"
invocation = "user"
+++

Run requirements engineering on `docs/product/requirements/` for: {{capability:arguments}}

The method — phases, SRS template, requirement IDs and attributes, the quality checklist, versioning, and
change control — is the `{{skill:requirements-engineering}}` skill. Load it with {{capability:skill-tool}} and
follow it; this command only picks the path, with me as the stakeholder.

## Kickoff — `docs/product/requirements/` does not exist

Run the skill's process, one phase at a time. Read the repo and any existing docs before asking me about
the problem, stakeholders, scope, needs, and constraints, and never invent an answer: an undecided item
goes to Open questions. Show me the conflicts, duplicates, and
dependencies Analysis finds, and settle them before anything is written. The SRS starts at version
`1.0.0`, every requirement `proposed`. Validation fixes what fails, then walks me through it; what I
confirm becomes `approved`.

## Change — the SRS exists

Run the skill's Change control. The request comes from {{capability:arguments}} or a `requirement-change`
issue; without an issue, open one first. Show me the impact analysis before editing, and apply it only
with my approval: a changed requirement keeps its ID, and a new one takes the next free ID in its group.
Then run the skill's Validation.

## Rules

- When a `{{command:spec}}` settles an Open question, the question is deleted, and its number is never
  reused.
- Do not write code from this command.

## Output

```text
Requirements:
- Version:   [old → new, and why that bump]
- Changed:   [IDs added / changed / retired]
- Impact:    [epics, specs, code affected / none]
- Checklist: [passed / what failed and was fixed]
- Open:      [questions still open / none]
- Request:   [#issue / kickoff]
```
