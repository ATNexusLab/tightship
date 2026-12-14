# UML

**Source:** [UML 2.5.1](https://www.omg.org/spec/UML/2.5.1/PDF), OMG formal/2017-12-05; the numbers below are
its clauses. The class diagram's rules were read in
[uml-diagrams.org](https://www.uml-diagrams.org/class-reference.html), not in the specification, so they cite
no clause. Neither do the other rules with no number, read in the same site's pages on
[sequence](https://www.uml-diagrams.org/sequence-diagrams-reference.html) and
[state machine](https://www.uml-diagrams.org/state-machine-diagrams.html) diagrams, written for UML 2.4 and 2.5.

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
- `loop` repeats its operand, with its limits in parentheses, `loop(1, 3)`, and a guard. `break` runs in place
  of the rest of the fragment around it, has a guard, and covers all of that fragment's lifelines. `critical`
  runs with nothing in between.
- `ref` names another sequence that runs at that point, over the lifelines that take part in it.
- A creation message points to the head of the new lifeline, which starts at that height. An `X` at the end of
  a lifeline is its destruction, and nothing comes after it.
- A message to itself returns to the same lifeline, on a second execution over the first. A lost message ends
  in a filled circle, and a found one starts in it.

### State machine

- A state is a rounded rectangle (14.2.4.4). The initial state is a filled circle (14.2.4.6), and the final
  one a filled circle inside another (14.2.4.5).
- The initial state has one outgoing transition at most, with no guard (14.5.6). The final state has none
  (14.5.2).
- A transition's label is `event [guard] / effect` (14.2.4.8). A time event uses `after` or `at` (13.3.4).
- A transition with no event fires when the state completes, which a simple state does on entry. With no
  guard either, it keeps the state's other transitions from ever firing (14.2.3.8.3).
- A state may list, below its name, `entry /`, `do /`, and `exit /` with what it does on entering, while in it,
  and on leaving.
- A composite state holds other states, with an initial state of their own. A transition that leaves its border
  leaves from any state inside. Dashed lines split it into regions, which are active at the same time.
- A choice is a diamond with one transition per guard, and an `else` so that one always holds. A junction is a
  small filled circle that joins transitions.
- A fork or a join is a thick bar, to or from states in different regions. The transitions on its split side
  have no event and no guard.
- `H` in a circle returns to the last state active inside, and `H*` to the last one at every depth. An entry
  point is a circle on the border, and an exit point a circle with a cross. A cross alone ends the machine.

### Class

- A class is a rectangle with its name. Two optional compartments below hold the attributes and the
  operations. An abstract class has its name in italics.
- An association is a solid line, with its name near the middle and a multiplicity at each end: `1`, `0..1`,
  `*` or `0..*`, `1..*`. The multiplicity at an end counts the objects of that end for one of the other.
- An open arrowhead at an end says the association can be followed to it.
- A generalization is a solid line with a hollow triangle at the general class.
- A composition has a filled diamond at the whole, whose parts belong to one whole at a time. An aggregation
  has a hollow one.
- A dependency is a dashed line with an open arrowhead, to what is depended on. A realization is a dashed line
  with a hollow triangle, to the interface.

## Pick the symbol

| The source says | Symbol |
| --- | --- |
| Sequence: it waits for the answer, or does not | Synchronous call, or asynchronous message |
| One of several outcomes, or a step only in some cases | `alt`, or `opt` |
| It tries again, or goes through a list | `loop`, with its limits |
| An error ends the flow early | `break` |
| Calls run at the same time | `par` |
| The steps are in another diagram | `ref` |
| A record or a session is created or removed | Creation message, or destruction |
| State: it goes on after a time | Transition with `after` or `at` |
| It depends on a condition checked at that point | Choice |
| Something is done on entering or leaving | `entry /`, `exit /` |
| The same exit applies to several states | Composite state, with one transition from its border |
| Two things advance apart | Regions, with a fork and a join |
| It goes back to where it was | History |
| Class: the part does not exist without the whole | Composition; with a life of its own, aggregation |
| One is a kind of the other | Generalization |
| A rule no line shows | Note |

## Convention

- A sequence has one lifeline per building block, named as the container diagram names it. Each message says
  what flows and the protocol.
- What happens only after one result of an `alt` goes inside that operand.
- A state machine is drawn for one entity whose lifecycle has rules. States with different exits or rules
  stay apart.
- An execution shows on each lifeline that answers a call.
- The happy path is the first operand of an `alt`, and the main row of a state machine.
- A class diagram holds the domain only: no controller, repository, or framework class. An attribute shows
  when the reader needs it, and an operation when it is a business rule.
