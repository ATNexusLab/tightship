# BPMN

**Source:** [BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF), OMG formal/2013-12-09; the numbers below
are its clauses. What is not here is looked up there.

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

### Gateways

- A gateway splits or joins flows (10.6.1). The exclusive one may show an `X`, used the same way across the
  diagram (10.6.2). The inclusive one shows an `O` (10.6.3), and the parallel one a `+` (10.6.4).
- A flow that leaves a parallel or an event-based gateway has no condition (8.4.13, 10.6.6).
- An event-based gateway has two or more outgoing flows, each to a Receive task or to a catching Message,
  Signal, Timer, Conditional, or Multiple event. Receive tasks and Message events do not mix in it, and its
  targets have no other incoming flow (10.6.6).

## Convention

- The flow names no database, queue, protocol, status code, or technology.
- A lane is a role, a department, or a business system. A participant from outside whose process is not
  detailed is a closed pool, never a lane.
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
