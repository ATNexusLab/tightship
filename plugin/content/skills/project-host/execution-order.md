# Execution order

The board shows what comes next, from top to bottom. An epic's order is written in four places: its
`Execution order` list (with each child's `Step <k> of <N>` line), the native order of its child items, their
dependency links, and the cards. When one changes, the others change in the same step, with no extra
question. A published spec stays as it is: from then on the order lives on the host.

**Where a card goes.** Position matters in Backlog and Todo; in the other stages, only the epic above its
child items does.

| Card | Stage | Place |
| --- | --- | --- |
| An epic being published, with its child items | Todo | Below the last card of the stage: the epic, then its children `1 → N`. An epic already in Todo keeps its place, and the children go right below it |
| A single issue published from its spec | Todo | Below the last card of the stage; one already in Todo keeps its place |
| A child added to a published epic | The stage of the epic's children that have not started, or Todo when all have | Its step in the sequence |
| The items of a new sprint | Todo | The order approved in `{{command:sprint}} plan` |
| An issue that depends on another, outside an epic | Backlog | Right below the one it waits for when that one is in Backlog, otherwise the end |
| Any other issue | Backlog | The end; it goes higher only when the user says so or a sprint picks it |

**The epic's card.** The epic moves to In Progress with its first child, and to each later stage only when
every child has reached it.

**The check.** Read the board back after placing cards, at the start of a delivery, and in
`{{command:sprint}}` `plan` and `close`, and compare it with the execution order. An issue is finished here
once it reaches Staging or Done.

- **A card above an unfinished issue it depends on, in the same stage:** fix it and report the move. A child
  item goes back to its step in the epic's sequence; any other card goes right below the one it waits for.
- **A card in Todo that waits for one in Backlog:** show it and ask, since pulling the other one up changes
  the sprint.
- **Any other difference:** the user may have moved the card on purpose. Show both orders, ask which one
  stays, and bring the other places in line with the answer.
- **An issue about to start that waits for an unfinished one:** say so before starting.
- **A view with an automatic sort:** report that it hides the manual order, and leave the view as it is.

Move only the cards that are out of place.
