# BPMN

**Source:** [BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF), OMG formal/2013-12-09; the numbers below
are its clauses. A rule with no clause was read in the text of [BPMN 2.0](https://www.omg.org/spec/BPMN/2.0/),
formal/2011-01-03, whose numbering differs. What is not here is looked up in the specification.

## Standard

### Out of its scope (7.2)

Organization charts, functional breakdowns, data models, strategy, and business rule models.

### Pools, lanes, and flows

| Element | Rule | Clause |
| --- | --- | --- |
| Pool with a process | A line separates the name from the content. | 9.3 |
| Closed pool | That line is optional. | 9.3 |
| Lane | No line separates the name from the content, unless it has sublanes. | 10.8 |
| Sequence flow | Solid line, filled arrowhead. It crosses neither the pool's border nor an expanded subprocess's. | 7.6.1, 8.4.13 |
| Message flow | Dashed line, open circle at the source, open arrowhead at the target. It links different pools only. | 9.4 |
| Association | Dotted line. | 8.4.1 |

- No sequence flow enters a start event or leaves an end event (Table 7.3).
- A message flow leaves a pool, an activity, a throwing message event, or a message end. It reaches a pool,
  an activity, a message start, or a catching message event (Table 7.4).
- Colors and sizes are free. A throwing event's marker is filled, and the line styles above are fixed (7.5).

### Activities

- A task and a subprocess are rounded rectangles with a thin border. A collapsed subprocess has a square
  with `+` (10.3.3, 10.3.5).
- A Send task has a filled envelope, a Receive task an empty one, a User task a person, and a Manual task a
  hand (10.3.3.1).
- A process reused elsewhere is a Call Activity, with a thick border (10.3.5, 10.3.6).
- A transaction has a double border. An ad hoc subprocess has a `~`, and its activities have no required order.
- A loop has a curled arrow. Multiple instances have three lines, vertical when they run at the same time and
  horizontal when one follows the other. Compensation has two triangles pointing left.
- A conditional flow that leaves an activity starts with a small diamond, and the activity has at least one
  other flow out. A default flow starts with a slash, and is taken when no other condition holds.
- An event subprocess has a dotted border, a start with a trigger, and no sequence flow in or out (10.3.5).

### Events

- A start has a thin line, an intermediate a double thin line, and an end a thick line (10.5.2 to 10.5.4).
- Start and end are optional, but a level with one has the other (10.5.2, 10.5.3).
- A boundary event only catches. It has no incoming flow and at least one outgoing, except compensation,
  which has none and uses an association (10.5.4).
- On the boundary, a solid line interrupts the activity and a dashed one does not. Error and Cancel always
  interrupt, and Cancel exists only on a transaction subprocess (10.5.4).
- A message intermediate event either receives or sends (10.5.4).
- A link source has one target, with the same name; a target may have several sources (10.5.4).

Where each type is allowed (Table 10.93). ESP is an event subprocess.

| Type | Start | ESP start, interrupting | ESP start, non-interrupting | Catch | Boundary, interrupting | Boundary, non-interrupting | Throw | End |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| None | x | | | | | | x | x |
| Message, Signal, Multiple | x | x | x | x | x | x | x | x |
| Timer, Conditional, Parallel Multiple | x | x | x | x | x | x | | |
| Error | | x | | | x | | | x |
| Escalation | | x | x | | x | x | x | x |
| Cancel | | | | | x | | | x |
| Compensation | | x | | | x | | x | x |
| Link | | | | x | | | x | |
| Terminate | | | | | | | | x |

### Data and artifacts

- A data object is a sheet with a folded corner, and a collection of them has three vertical lines. An input
  has a hollow arrow, and an output a filled one.
- A data store is a cylinder. It outlives the process, and a data object does not.
- A dotted association links data to the activity, and its arrowhead says whether the data is read or written.
- An annotation is an open bracket with text, linked by an association. A group is a rounded rectangle with a
  dashed border, and it changes nothing in the flow.

### Gateways

- A gateway splits or joins flows (10.6.1). The exclusive one may show an `X`, used the same way across
  the diagram (10.6.2). The inclusive one shows an `O` (10.6.3), and the parallel one a `+` (10.6.4). The
  complex one shows an asterisk.
- A flow that leaves a parallel or an event-based gateway has no condition (8.4.13, 10.6.6).
- An event-based gateway has two or more outgoing flows, each to a Receive task or to a catching Message,
  Signal, Timer, Conditional, or Multiple event. Receive tasks and Message events do not mix in it, and its
  targets have no other incoming flow (10.6.6).

## Pick the symbol

| The source says | Symbol |
| --- | --- |
| Someone does it in a system, or by hand with no system | User task, or manual task |
| The system does it alone | Service task |
| It sends something to someone outside, or waits for it | Send or receive task, or a message event |
| It decides by a rule with several conditions | Business rule task, with its decision table |
| Only one path is taken | Exclusive gateway |
| Every path is taken at the same time | Parallel gateway, to split and to join |
| One or more paths are taken | Inclusive gateway, to split and to join |
| The path depends on what happens first: an answer or a deadline | Event-based gateway |
| It goes on when some of the paths arrive, such as 2 of 3 opinions | Complex gateway, with an annotation that says the rule |
| If nothing else applies | Default flow |
| It starts on a date, every month, or after a time | Timer start |
| It waits until a date, or for a time | Timer intermediate event |
| There is a deadline, and the work stops when it passes | Interrupting timer on the activity's border |
| There is a deadline, and the work goes on after a reminder | Non-interrupting timer on the border |
| The work fails and takes another path | Error on the border |
| Someone above has to be told or has to decide | Escalation |
| It starts or goes on when a fact becomes true | Conditional event |
| Several processes have to know | Signal |
| What was done has to be undone | Compensation event, linked to the activity that undoes it |
| It repeats until something is right | Loop marker, or a return through an exclusive gateway when another person corrects it |
| It is done once per item, or by several people | Multiple instances, parallel or sequential |
| Something may happen at any time in the process | Event subprocess |
| A group of steps is all done or all undone | Transaction |
| The steps have no fixed order | Ad hoc subprocess |
| The same process is used by others | Call activity |
| Everything stops, whatever is still running | Terminate end |
| A document is filled in, read, or produced | Data object, with its state in brackets: `Request [signed]` |
| A record is kept after the process ends | Data store, named as the business names it |
| A law, a limit, or a note explains a step | Annotation |
| A line would cross the whole diagram | A pair of link events |

## Convention

- The flow names no database, queue, protocol, status code, or technology.
- A lane is a role, a department, or a business system. A participant from outside whose process is not
  detailed is a closed pool, never a lane.
- Each result of the process has its own end event, named after it.
- A split is closed by a gateway of its own type, unless its paths end apart.
- A level has 10 activities or fewer ([Style Rules](https://www.trisotech.com/bpmn-style-rules/)); more than
  that goes into a subprocess.
- The drawing is monochrome and runs from left to right, except for returns.

| Element | Name | Example |
| --- | --- | --- |
| Activity | verb and object | `Review the request` |
| Event | the fact that happened | `Request received` |
| Exclusive or inclusive split | a question | `Is there a vacancy?` |
| Its outgoing flows | the answer | `Yes`, `In person` |
| Message flow | a noun | `Booking receipt` |

Joins, parallel gateways, and event-based gateways have no label.
