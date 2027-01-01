# GitLab Free

Specific mechanics for the `GitLab Free` scenario. Read alongside [`SKILL.md`](SKILL.md) and
[`gitlab.md`](gitlab.md).

## Board and labels (`bootstrap project`)

- Keep one project board with **one** board label: `In progress` (`glab label create -n "In progress" -c "#f0ad4e"`).
  Never create labels for Backlog, Todo, In Review, Staging, or Done.
- Keep the `epic` label for parent issues that hold child Tasks.
- No custom group statuses, no scoped labels, no iterations, no weight, and no `blocked by` links exist on
  Free.

## Product milestones and sprints

- **Product milestones (M1, M2):** live only in `docs/product/roadmap/README.md`, because GitLab Free allows
  one milestone per issue and uses it for sprints.
- **Sprints:** use native Milestones:
  - Create: `glab milestone create --title "Sprint <N>" --start-date YYYY-MM-DD --due-date YYYY-MM-DD`
  - Assign an issue or task to the sprint: `glab issue update <id> --milestone "Sprint <N>"`
  - Return an item to Backlog: `glab issue update <id> --milestone ""`
  - Close at `{{command:sprint}} close`: `glab milestone edit <milestone-id> --state-event close`

## Epics, child tasks, and dependencies

- **Single issue:** `glab issue create --title "<title>" --description-file <file> --label <labels>`
  (with `--milestone "Sprint <N>"` when entering a sprint), or
  `glab issue update <id> --description-file <file>`.
- **Split epic:**
  1. Create or update the parent as a native Issue with label `epic` (plus `area:*`) and the sprint milestone.
     It is the epic's only card, so it holds the epic's place in the queue and moves to `In progress` with
     the first Task. It carries no points, so nothing counts twice.
  2. Create each child as a native Task in strict linear order `1 → N`:
     `glab work-items create --type task --title "<title>" --description-file <file> --parent <epic-iid>`
     Assign the sprint milestone and labels to each Task as needed
     (`glab work-items update <task-iid> --milestone "Sprint <N>"`).
  3. **Known cost:** Tasks have `isFilterableBoardView: false` and do not show as cards on the project board.
     They still accept milestones, labels, and closing by merge request (`Closes #<task-iid>`).
- **Dependencies:** Free only has `relates to`. Link each dependent item to its predecessor with:

  ```sh
  glab api -X POST projects/:fullpath/issues/<id>/links \
    -f target_project_id=<project-id> \
    -f target_issue_iid=<prev-iid> \
    -f link_type=relates_to
  ```

  State the execution order explicitly in the item body (`After #<prev>`): `relates to` has no direction, so
  this line and the order of the Tasks are what the check reads.
- **Order:** place the parent's card in the list and the Tasks inside the parent, by `gitlab.md`'s "Execution
  order".

## Estimates

GitLab Free has no native `Weight` field, and native time tracking measures time rather than relative size.
Record estimates (`1`, `2`, `3`, `5`, `8` points) in the item × points table inside
`docs/product/roadmap/sprints/sprint-NN.md`.

## Board stages and card transitions

| Stage | State on GitLab Free | Command |
| --- | --- | --- |
| Backlog | Open, no milestone | `glab issue update <id> --milestone "" --unlabel "In progress"` |
| Todo | Open, sprint milestone | `glab issue update <id> --milestone "Sprint <N>"` |
| In Progress | Label `In progress` | `glab issue update <id> --label "In progress"` |
| In Review | In progress + open MR | — (read from open MRs) |
| Staging | In progress + MR merged to integration branch | — (read from merged MRs) |
| Done | Closed | `glab issue close <id>` (and `--unlabel "In progress"` if present) |
| Canceled / duplicate | Closed with reason in comment | `glab issue note <id> -m "<reason>" && glab issue close <id>` |

Move the card **once** when work starts (`--label "In progress"`). Closing the issue handles `Done`.
