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
3. Pick the symbol for each item of that list in the notation's file, going through its whole set. The most
   specific symbol that says what the source says is the one to use: a deadline is a timer event, not a task
   named "Wait 5 days"; work done at the same time is a parallel gateway, not two tasks in a row.
4. Apply the standard first, then the conventions. A convention never overrides the standard.
5. Decide every position before writing the file: the columns and rows, the main path in one straight line,
   and the side each arrow leaves and enters by. The tool's file has the measures.
6. Render the diagram, open the image, and go through [the visual check](#the-visual-check). What fails is
   fixed and rendered again, until nothing fails.
7. Compare each element with its source once more, then hand it over. What the source leaves open, such as who
   does a step, is named in the reply and never settled by the drawing: it shows only what the source says.

## The visual check

Look at the whole image first, then at each region enlarged. A diagram with one failure is not handed over.

- **Text:** every word is whole, inside its shape or clear of every line, and as large as its level asks.
- **Lines:** none crosses a shape or a label, or has a small step where it should be straight. Two lines
  cross only when no other placement avoids it, and two lines never run over each other, except those that
  join into the same arrow.
- **Labels:** each one is next to the line or the symbol it names, and could not be read as another's.
- **Alignment:** shapes of the same kind have the same size, and their centers share a row or a column.
- **Space:** the gaps between neighbors are even, nothing touches the edge of the image, and no large area is
  empty while another is crowded.
- **Markers:** each icon, arrowhead, and border style shows, and is the one the notation asks for.
- **Reading:** the eye finds the start, follows the main path with no explanation, and gets the answer to the
  question. When it does not, the shapes are placed again or the diagram is split.

## Review a diagram

Render it, then check, in this order: the question it answers and whether this is its notation, each element
against its source, the notation's standard, its conventions, and the visual check. Report each failure with
the element, the rule it breaks, and the fix. Nothing is changed unless the change was asked for.

In each notation's file, **Standard** is what its source demands and **Convention** is this workflow's. A
source read only in part says so.
