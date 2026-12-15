# 0007. A diagram is picked by the question it answers

- Status: accepted
- Date: 2026-12-14

## Context

[ADR 0004](0004-documentation-follows-an-order-of-standards.md) fixes one notation per doc type, and the docs
skill sums each one up in a few lines. Two problems followed. The summaries left out rules of the standards
and produced invalid diagrams ([#174](https://github.com/ATNexusLab/tightship/issues/174)). And a notation
fixed by doc type ignores who reads it: UML speaks to a developer and BPMN to whoever runs a process. The full
set was also asked of every project, so small ones kept diagrams nobody opened.

## Decision

**A diagram is picked by the question it answers, from a box of notations, and only when text or a table does
not answer it.**

- One skill, `diagrams`, maps each question to a notation and says when not to use it. It opens one file per
  notation, with what the standard demands kept apart from the workflow's convention.
- The order of standards of ADR 0004 still picks the notation that enters the box. The box adds decision
  tables from DMN, user flows, service blueprints, and UML class diagrams of the domain. A table of role ×
  action replaces the use case diagram.
- The notation and the drawing tool are separate. draw.io is the primary tool and Mermaid the secondary. The
  project chooses per diagram type.
- A project has a core of diagrams, C4 context and container, and crow's foot when it has a database. Any
  other needs a reason.
- When nothing in the box answers, the agent proposes another notation and the adopter decides.

## Consequences

- Each reader gets a diagram they can read, and each diagram exists for a reason.
- Changing the drawing tool does not touch a notation's rules.
- A session loads one skill description, and the agent reads only the files it needs.
- A repository's existing use case diagrams become a table, and are deleted once the adopter approves.
- Two repositories may draw the same type in different tools. Within one, a type has one tool.

## Alternatives considered

- **One skill per notation.** Rejected: every session would load about 12 descriptions, in projects that draw
  nothing too, and the rule of which to use would have no home.
- **UML for everything it covers.** Rejected: the people who run a process do not read it.
- **Only draw.io, or only Mermaid.** Rejected: the first binds every adopter to one program, and the second
  has no BPMN or Chen.
- **The full set in every project, as before.** Rejected: it costs upkeep in every pull request, for diagrams
  with no reader.
