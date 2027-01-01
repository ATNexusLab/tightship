+++
name = "sprint"
description = "Plan a sprint (building the roadmap on first run) or close the current one"
argument-hint = "plan | close"
invocation = "user"
+++

Run the sprint step for this repo: {{capability:arguments}}

The backlog lives on the project host (configured by `{{command:bootstrap}}`); the plan and its history
live in `docs/product/roadmap/`, written with the templates of `{{skill:project-docs}}`'s `roadmap.md`,
loaded with {{capability:skill-tool}}. Status is never mirrored into the docs — the host owns it.

Load `{{skill:project-host}}` with {{capability:skill-tool}}. Before anything else, check that the project
host's board and sprint setup exist (`{{command:bootstrap}} project` creates them), and the SRS
(`{{command:requirements}}`). When something is missing, say what it is and the command that creates
it, and ask whether to go on before writing anything.

Board stages, sprint fields, product milestones, and estimates follow the repository's scenario in
`{{skill:project-host}}`. Only the current sprint is planned in detail; the next one is planned when it
closes.

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: the sprint's first item,
with `{{command:spec}}` when it is a feature with no closed spec, otherwise `{{skill:grilling}}`. The next
step is named, never started: no command runs the next one by itself.

## `plan`

### 1. Roadmap — only when `docs/product/roadmap/` is missing, or a milestone has no epics yet

Read [`milestone-epics.md`](sprint/milestone-epics.md) and follow it.

### 2. Refinement

Every open `requirement-change` issue gets decided before the sprint is picked. Rejected ones are closed with
the reason. For the approved ones, name `{{command:requirements}}` with each issue number for the user to run,
since only the user starts it, and wait for the new version. The sprint then plans against that version of
`docs/product/requirements/`, its **baseline**.

### 3. The sprint

- First check for stale board cards (merges made on the site) and the execution order, and fix them via
  `{{skill:project-host}}`.
- Pick the Sprint Goal: one sentence a user could observe when it ends. Then the items that reach it,
  in dependency order: an epic whole, or the part of one that the Sprint Goal needs.
- Estimate each item from `docs/product/roadmap/estimation.md` and the items that already closed: propose 1,
  2, 3, 5, or 8 points, citing the closed item it resembles and its estimate. An epic with child items gets
  none, as `roadmap.md` says.
- Ask each person assigned to the sprint how many days they have for it. The cap is the average points per
  person-day of the last three sprints in `estimation.md`, or of those there are, times the person-days.
  With no sprint there yet, say the plan has no cap. Items past the cap are cut, or kept by my explicit
  decision, which the sprint's plan records with its reason.
- An item whose epic has no closed spec gets one before any code — list those specs as the sprint's
  first work, each a `{{command:spec}}` followed by `{{command:epic}}`, which the user runs to publish the issue
  (and child items only when the spec splits).
- Agree the Sprint Goal, the items, their order, and their estimates with me. Then assign each item to the
  sprint, record its estimate (native field on GitHub/GitLab Premium, or the item × points table in
  `sprints/sprint-NN.md` on GitLab Free), move it to `Todo`, and place the cards in the agreed order, checked
  as `{{skill:project-host}}`'s "Execution order" says. Write `docs/product/roadmap/sprints/sprint-NN.md`
  with its requirements baseline and its estimate, and link it from the roadmap's `README.md`.

Only this sprint is planned in detail. The next one is planned when this one closes.

## `close`

Read [`close.md`](sprint/close.md) and follow it.

## Output

```text
Sprint <N>:
- Sprint Goal: [one sentence]
- Baseline:    [docs/product/requirements/ v<version> · change requests decided: #… / none]
- Items:       [#n title — Status · points], in dependency order
- Estimate:    [points planned · capacity <person-days> · cap <points> / no cap yet · within / over, by decision]
- Velocity:    [last sprint: planned · delivered · carried · average of last 3 · misses recorded: #… / none]
- Specs:       [needed before code / all closed]
- Roadmap:     [docs/product/roadmap/ updated — what changed]
- Carried:     [from the previous sprint / none]
- Docs drift:  [findings proposed as items: #… / none]
- Next:        [<command or skill> — why]
```

Apply the contract's authorization rule to commits that update the docs.
