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

The board shows what comes next, from top to bottom. Where each card goes and how the order is checked are in
[`execution-order.md`](execution-order.md): read it before placing a card, when a child item of an epic
changes stage, at the start of a delivery, and in `{{command:sprint}}` `plan` and `close`.

## Pull / merge request rules

The active scenario's file holds only the commands. Each of these runs only when the user asks, by the rules
of the piece that owns it:

- **Reviewing someone else's PR/MR:** `{{command:pr-review}}`.
- **Comments received on your own PR/MR, and merging:** `{{skill:delivery}}`, loaded with
  {{capability:skill-tool}} before the first host call.
