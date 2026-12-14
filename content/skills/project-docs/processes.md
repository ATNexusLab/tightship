# Business processes

The templates of `docs/product/processes/`, which holds one page per business process where work passes from
one person or role to another. Folder and file names follow the language of the docs
([`folder-names.md`](folder-names.md)).

When no one hands work to anyone in the project, `docs/product/processes/` does not exist, and
`docs/product/README.md` states why in one line:

```markdown
No `processes/` folder: work does not pass between people in this project.
```

## `README.md`

```markdown
# Processes

| Process | Starts when | Ends when | Participants |
| --- | --- | --- | --- |
| [<Process name>](<process>.md) | <trigger> | <outcome> | <roles> |
```

## `<process>.md`

Every process page keeps these six sections in this order, written in the words of
`docs/product/requirements/glossary.md` so the team can validate it without reading code. Load
`{{skill:diagrams}}` with {{capability:skill-tool}} before drawing or reviewing its BPMN diagram or any
decision table.

```markdown
# <Process name>

## Purpose, start, and end

<What this process is for.>

- **Starts when:** <trigger event or condition>.
- **Ends when:** <each outcome that closes the process>.

## Participants

| Role | Responsibility |
| --- | --- |
| <role or external participant> | <what this participant does in the process> |

## Process diagram

![<Process name>](diagrams/process-<name>.drawio.svg)

## Today and with the system

- **Today:** <how the work runs now, step by step or by hand>.
- **With the system:** <what the system takes over, enforces, or changes>.

## Rules, deadlines, and exceptions

- <Rule, deadline, or exception> — [BR-NN](../requirements/business-rules.md#br-nn).

## Requirements

- [FR-<AREA>-01](../requirements/functional/<area>.md#fr-<area>-01) — <short name>
```

- Name no database, queue, protocol, field type, or error code in the process page or its diagram.
- When a step depends on several conditions, write a decision table (`{{skill:diagrams}}`) and link it
  from the step and from `Rules, deadlines, and exceptions`.
- Write every heading and sentence in the repository's doc language; keep `FR`/`NFR`/`BR` IDs and their
  anchors intact.
