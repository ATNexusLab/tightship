+++
name = "diagrams"
description = "Use before drawing, changing, or reviewing any diagram or decision table: picks the notation by the question it answers, and holds each standard's rules."
+++

# Diagrams

A diagram answers one question for one reader. The question picks the notation, and the notation's file
holds its rules.

**Scope.** This skill decides the notation, its rules, and how the drawing tool is used. The folder and the
file name of a diagram are `{{skill:project-docs}}`.

## Pick the notation

Text or a table comes first. A diagram is drawn when the order or the links do not read well in them.

| The question | Answered by | Not for | File |
| --- | --- | --- | --- |
| How does the work pass from one person to another? | BPMN | Databases, queues, protocols, names of technology | [`bpmn.md`](bpmn.md) |
| What is the rule, when it depends on several conditions? | Decision table | A rule with one condition, which is a sentence | [`decision-table.md`](decision-table.md) |
| Who can do what? | Table of role × action | The order in which things happen | none |
| Which screens does a person go through in a task? | User flow | What happens inside the system | [`user-flow.md`](user-flow.md) |
| How does a service work at the counter, on the site, and behind them? | Service blueprint | A process with no one served | [`service-blueprint.md`](service-blueprint.md) |
| Which parts exist, and whom do they talk to? | C4 | The order of the calls | [`c4.md`](c4.md) |
| In which order do the parts talk? | UML sequence | Work people do | [`uml.md`](uml.md) |
| Which situations does one thing go through? | UML state machine | The steps of a process | [`uml.md`](uml.md) |
| Which objects does the domain have? | UML class, the domain only | The whole code, which the editor generates on demand | [`uml.md`](uml.md) |
| Which concepts does the business have, before the tables? | Chen | Columns and types | [`chen.md`](chen.md) |
| Which tables exist? | Crow's foot | A project with no database | [`crows-foot.md`](crows-foot.md) |

- **One diagram, one question.** A second question is a second diagram.
- **Notations combine by reference:** a BPMN task with a complex rule points to its decision table.

**Nothing in the table answers?** Draw nothing. Reply with the notation you propose, why it fits, and what it
would show, then end the turn: the adopter decides first. This holds even when the request names a kind of
diagram the table lacks, such as a hardware block diagram or a network map, since a name leaves open which
standard's rules it follows.

## Pick the tool

The root `AGENTS.md` names the project's drawing tool, for all diagrams or per type. Where it says nothing,
the tool is draw.io. A tool with no file here is used as the adopter asked.

| Tool | File |
| --- | --- |
| draw.io | [`drawio.md`](drawio.md) |
| Mermaid | [`mermaid.md`](mermaid.md) |

A decision table and a table of role × action are Markdown, with no drawing tool.

## Draw

1. Read the file of the notation and the file of the tool, and no other.
2. List what the diagram must show from its source: the requirement, the rule, the architecture, or the
   database. An element with no source stays out, and a fix adds the fewest elements.
3. Apply the standard first, then the conventions. A convention never overrides the standard.
4. Render the diagram, open the image, and look at it. No text is cut or touches a border or a line, every
   marker shows, and no line runs over a label. What fails is fixed and rendered again.
5. Compare each element with its source once more, then hand it over.

In each notation's file, **Standard** is what its source demands and **Convention** is this workflow's. A
source read only in part says so.
