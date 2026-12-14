# UML

**Source:** [UML 2.5.1](https://www.omg.org/spec/UML/2.5.1/PDF), OMG formal/2017-12-05; the numbers below are
its clauses. The class diagram's rules were read in
[uml-diagrams.org](https://www.uml-diagrams.org/class-reference.html), not in the specification, so they cite
no clause.

This file covers sequence, state machine, and class. Who can do what is a table of role × action, not a use
case diagram.

## Standard

Colors and line widths are free. Filled and hollow shapes mean different things (6.4.1).

### Sequence

- A lifeline is a rectangle with a vertical line below it, which may be dashed (17.3.4). An execution is a
  thin rectangle over the line (17.2.4.4).
- A message never goes up between its sending and its receipt (17.4.4.1):

  | Message | Line | Arrowhead |
  | --- | --- | --- |
  | Synchronous | solid | filled |
  | Asynchronous | solid | open |
  | Reply | dashed | open or filled |
  | Creation | dashed | open |

- A reply is the return of a synchronous call (17.4.3.1). An event or a notification is not a reply.
- A fragment has a solid border and its operator in a pentagon at the top left. Dashed horizontal lines
  separate its operands (17.6.4.3).
- A guard is true or false, or `else`. It is in square brackets, over the lifeline of the operand's first
  event and above that event (17.6.4.2).
- `alt` runs one operand at most (17.6.3.7), and `opt` runs its only operand or nothing (17.6.3.8). `par`
  interleaves the events of different operands and keeps the order inside each one (17.6.3.10).

### State machine

- A state is a rounded rectangle (14.2.4.4). The initial state is a filled circle (14.2.4.6), and the final
  one a filled circle inside another (14.2.4.5).
- The initial state has one outgoing transition at most, with no guard (14.5.6). The final state has none
  (14.5.2).
- A transition's label is `event [guard] / effect` (14.2.4.8). A time event uses `after` or `at` (13.3.4).
- A transition with no event fires when the state completes, which a simple state does on entry. With no
  guard either, it keeps the state's other transitions from ever firing (14.2.3.8.3).

### Class

- A class is a rectangle with its name. Two optional compartments below hold the attributes and the
  operations. An abstract class has its name in italics.
- An association is a solid line, with its name near the middle and a multiplicity at each end: `1`, `0..1`,
  `*` or `0..*`, `1..*`. The multiplicity at an end counts the objects of that end for one of the other.
- An open arrowhead at an end says the association can be followed to it.
- A generalization is a solid line with a hollow triangle at the general class.
- A composition has a filled diamond at the whole, whose parts belong to one whole at a time. An aggregation
  has a hollow one.

## Convention

- A sequence has one lifeline per building block, named as the container diagram names it. Each message says
  what flows and the protocol.
- What happens only after one result of an `alt` goes inside that operand.
- A state machine is drawn for one entity whose lifecycle has rules. States with different exits or rules
  stay apart.
- A class diagram holds the domain only: no controller, repository, or framework class. An attribute shows
  when the reader needs it, and an operation when it is a business rule.
