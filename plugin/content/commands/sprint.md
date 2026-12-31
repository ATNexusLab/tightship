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

Load `{{skill:workflow}}` and `{{skill:project-host}}` with {{capability:skill-tool}} and run the entry check
for this command before anything else; the report ends with `{{skill:workflow}}`'s `Next:` line. Board
stages, sprint fields, product milestones, and estimates follow the repository's scenario in
`{{skill:project-host}}`. Only the current sprint is planned in detail; the next one is planned when it
closes.

## `plan`

### 1. Roadmap — only when `docs/product/roadmap/` is missing, or a milestone has no epics yet

- Split the next unplanned milestone of `docs/product/requirements/` into epics. An epic is one
  capability a user can observe, sized to be specced as one `{{command:spec}}`.
- The requirement coverage of `roadmap.md` holds before anything is written: a requirement with no
  epic, or with two, is fixed first.
- Run a `{{skill:grilling}}` session over the split: the epics, their order, and what each covers. Nothing is
  created before it closes.
- On scenarios with native product milestones (GitHub, GitLab Premium), create the milestone `M<N> — <name>`
  on the host if it does not exist. On GitLab Free, milestones serve sprints, so product milestones live only
  in `docs/product/roadmap/`.
- Create each epic on the host via `{{skill:project-host}}` (in Backlog, with its `area:*` label, and the
  product milestone when native). Body:

  ```markdown
  <One sentence: what the user can do when this epic is done.>

  **Covers:** FR-<AREA>-NN, NFR-<CHAR>-NN
  **Spec:** pending — written when the epic enters a sprint.
  ```

- Write `docs/product/roadmap/README.md`: the milestone (with its host link when native), its epics with
  issue/epic numbers, and the requirement coverage table.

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

1. Check for stale board cards (merges made on the site) and the execution order, and fix them via
   `{{skill:project-host}}`. List the sprint's items from the host: done — Staging or Done (on GitLab with an
   integration branch, read Staging from MRs already merged into it) — and not done. An item in Staging is
   done for the sprint; the release closes it.
2. For each item not done: why, and whether it carries over to the next sprint or returns to Backlog —
   I decide.
3. Write the dated result into `docs/product/roadmap/sprints/sprint-NN.md`. On scenarios with native product
   milestones, close the host milestone once every issue in it is closed; on GitLab Free, close the sprint
   milestone.
4. Measure the estimates. Sum the points planned, delivered, and carried. For each item, propose its
   actual size in points from its diff and its days in progress, and I confirm it. Each item whose actual
   size is more than half over or under its estimate gets one line with its cause: scope grew, a
   dependency, underestimated, or overestimated. Append the sprint's row and those lines to
   `docs/product/roadmap/estimation.md`, with the average of the last three sprints recomputed.
5. Run `tightship docs check`, and read each doc under `docs/system/` against the code its `covers` lists:
   does it still hold? Each finding, and each doc that no longer holds, is proposed as an item of the next
   sprint, to be realigned by `{{command:docs}}` with its group; it becomes one at my word.
6. A requirement or architecture change the sprint revealed → report it here, naming
   `{{command:requirements}}` for the user to run, or the ADR to write.
7. Then run `plan` for the next sprint.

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
