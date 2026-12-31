+++
name = "project-host"
description = "Use before any project-host operation (issues, epics, sprints, boards, pull or merge requests, reviews, received review comments, or merging): picks the host and plan, enforces native resources, and holds each scenario's exact commands."
+++

# Project Host

One host-neutral interface over the project host's native tools. Commands and other skills state the step;
this skill holds how each host and plan executes it.

**Rule: native resources are always better.** Never improvise with labels what the host and plan provide
natively.

## Pick the scenario

Check the repository's root `AGENTS.md` for `Project host: <scenario>`, where `<scenario>` is one of:

| Scenario | Read |
| --- | --- |
| `GitHub` | [`github.md`](github.md) |
| `GitLab Free` | [`gitlab.md`](gitlab.md) and [`gitlab-free.md`](gitlab-free.md) |
| `GitLab Premium` | [`gitlab.md`](gitlab.md) and [`gitlab-premium.md`](gitlab-premium.md) |

Read only the file(s) of the active scenario.

- **Missing line:** detect the host from `git remote get-url origin`. On GitLab, detect the plan by checking
  whether the top-level group's GraphQL `workItemTypes` includes `Epic` (see [`gitlab.md`](gitlab.md); do
  not trust `namespaces/<group>` plan alone, as it can return `null`). In `{{command:bootstrap}}`, confirm the
  detected scenario with the user and record `Project host: <scenario>` in root `AGENTS.md`. Outside
  `{{command:bootstrap}}`, proceed with the detected scenario and suggest recording the line in `AGENTS.md`.
- **Plan mismatch:** if a native feature fails because the group or repository lacks that plan (for example,
  iterations, epics, weight, status, or `blocked by` rejected on GitLab), **stop** and report that the
  `Project host` line in `AGENTS.md` is outdated. Do not fall back silently to workarounds.

## Concept mapping

| Concept | GitHub | GitLab Premium | GitLab Free |
| --- | --- | --- | --- |
| Product milestone (M1, M2) | Milestone | Milestone | `docs/product/roadmap/` only |
| Sprint | Project `Sprint` iteration | Iteration | Milestone |
| Split epic | Issue + sub-issues (`--parent`) | Native Epic + child Issues | Issue + child Tasks (no board card for Tasks) |
| Estimate | Project `Estimate` number field | `Weight` | Item × points table in `sprints/sprint-NN.md` |
| Dependencies | `--blocked-by` | `blocked by` | `relates to` + execution order in issue text |
| Change request | Pull request (PR) | Merge request (MR) | Merge request (MR) |

## Board states and card movement

GitHub keeps its six columns: `Backlog` · `Todo` · `In Progress` · `In Review` · `Staging` · `Done`.

GitLab uses its own naming in three states/columns, with no group-level custom statuses:

| Stage | GitHub | GitLab Premium | GitLab Free |
| --- | --- | --- | --- |
| Backlog | `Backlog` | `To do` without iteration | Open without milestone |
| Todo | `Todo` | `To do` in the sprint's iteration | Open in the sprint's milestone |
| In Progress | `In Progress` | `In progress` | Label `In progress` (only board label needed) |
| In Review | `In Review` | In progress with an open MR | In progress with an open MR |
| Staging | `Staging` | In progress with MR merged (only with integration branch) | In progress with MR merged (only with integration branch) |
| Done | `Done` | `Done` | Closed |
| Canceled / duplicate | Closed with reason | `Won't do` / `Duplicate` | Closed with reason in a comment |

- **Automatic card movement:** moving the board card is part of the requested step, with no extra question.
  - On **GitHub**, move the card to `In Progress` when work starts, `In Review` when opening the PR, and
    `Staging` after merging into an integration branch; native automation moves closed issues to `Done`.
  - On **GitLab**, move the card **once**, when work starts (`In progress` status on Premium; label
    `In progress` on Free). Closing the issue handles `Done` (and removes `In progress` on Free if still
    present). `{{command:sprint}} close` reads `Staging` from MRs already merged into the integration branch.
- **Stale cards:** when a merge happened on the host's web UI and left a card behind, fix it at the start of
  the next delivery or during `{{command:sprint}}`.
- **Native automation stays:** keep closing keywords (`Closes #<n>`) and built-in "closed → Done" automation
  active; never duplicate what the host already automates.

## Execution order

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

## Pull / merge request rules

- **Reviewing someone else's PR/MR (`{{command:pr-review}}`):** always present the briefing in chat first.
  Publish a review or comment on the host only when the user asks, after showing the exact text and getting
  approval. Submit a formal `approve` or `request-changes` only when the user asks for it explicitly.
- **Comments received on your own PR/MR (`{{skill:delivery}}`):** fetch open review threads, triage each
  comment critically in chat (fix, clarify, or push back), apply only approved changes, and post replies or
  resolve threads only after the user approves the exact text.
- **Merging (`{{skill:delivery}}`):** merge only when the user asks. Before merging, check CI/pipeline status,
  required approvals, and merge conflicts; stop immediately on a failing pipeline or missing approval. Use the
  repository's configured merge method, then verify issue state and board card. Deleting the branch is still
  asked separately. Release stays with each project; this flow only ensures delivered issues are closed and
  the board reflects it.
