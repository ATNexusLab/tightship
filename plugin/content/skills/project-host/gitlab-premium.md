# GitLab Premium

Specific mechanics for the `GitLab Premium` scenario using native Premium features. Read alongside
[`SKILL.md`](SKILL.md) and [`gitlab.md`](gitlab.md).

## Board and status (`bootstrap project`)

- Use GitLab's built-in statuses (`To do`, `In progress`, `Done`, `Won't do`, `Duplicate`). Do **not** create
  custom statuses in the top-level group (they apply to the entire group and require Maintainer or Owner).
- Do not create status labels (`In progress`, etc.) — native status replaces them.
- If any Premium feature below (`epic`, `iteration`, `weight`, `--status`, or `is_blocked_by`) fails because
  the group does not have Premium, **stop** and report that `Project host: GitLab Premium` in `AGENTS.md` is
  outdated.

## Product milestones and sprints

- **Product milestones (M1, M2):** use native Milestones:
  - Create: `glab milestone create --title "M<N> — <name>" --description "<goal>"`
  - Assign: `glab work-items update <iid> --milestone "M<N> — <name>"`
  - Close when every issue in it is closed: `glab milestone edit <milestone-id> --state-event close`
- **Sprints:** use native Iterations (defined at the group level):
  - List iterations via GraphQL:

    ```sh
    glab api graphql -f query='query { group(fullPath: "<group>") { iterations(state: current) { nodes { id title startDate dueDate } } } }'
    ```

  - Assign an issue to the sprint's iteration: `glab work-items update <iid> --iteration <iteration-id>`
  - List the sprint's items: `glab work-items list --output json` filtered by the iteration ID, or GraphQL on
    `project.issues(iterationId: [...])`.

## Epics, child issues, estimates, and dependencies

- **Single issue:** `glab issue create --title "<title>" --description-file <file> --label <labels>`
  (with `--milestone "M<N> — <name>"` and `--weight <points>`), or
  `glab work-items create --type issue --title "<title>" --description-file <file> [--iteration <id>]`.
- **Split epic:**
  1. Create or update the parent as a native group Epic:
     `glab work-items create --type epic --group <group> --title "<title>" --description-file <file>`
     (or `glab work-items update <epic-iid> --group <group> --description-file <file>`).
  2. Create each child as a native Issue in strict linear order `1 → N`, attached to the parent Epic:
     `glab work-items create --type issue --title "<title>" --description-file <file> --parent <epic-ref>`
     (plus `--iteration <id>` when entering the current sprint).
     Note that on GitLab Premium, child Issues appear on the project board (`isFilterableBoardView: true`)
     while the parent Epic does not (`false`).
  3. Order the cards of the child Issues in the list, and the children inside the Epic, by `gitlab.md`'s
     "Execution order".
- **Epic status:** the Epic has no card, but its native status follows its children:
  `glab work-items update <epic-iid> --group <group> --status in-progress` with the first one. Status for
  epics is on by default from GitLab 19.7; on an older instance leave the Epic as it is. Its absence is not a
  plan mismatch.
- **Estimates:** use native `Weight` (`1`, `2`, `3`, `5`, `8` points):
  `glab work-items update <iid> --weight <points>` (or `glab issue update <iid> --weight <points>`).
  An Epic with child Issues carries no weight of its own so points are not counted twice.
- **Dependencies:** use native `blocked by`:

  ```sh
  glab api -X POST projects/:fullpath/issues/<id>/links \
    -f target_project_id=<project-id> \
    -f target_issue_iid=<prev-iid> \
    -f link_type=is_blocked_by
  ```

## Board stages and card transitions

| Stage | Status on GitLab Premium | Command |
| --- | --- | --- |
| Backlog | `To do`, no iteration | `glab work-items update <iid> --status todo` |
| Todo | `To do`, in sprint iteration | `glab work-items update <iid> --status todo --iteration <id>` |
| In Progress | `In progress` | `glab work-items update <iid> --status in-progress` |
| In Review | `In progress` + open MR | — (read from open MRs) |
| Staging | `In progress` + MR merged to integration branch | — (read from merged MRs) |
| Done | `Done` | Closing the issue sets `Done` (verify; or `--status done`) |
| Canceled | `Won't do` | `glab work-items update <iid> --status wont-do && glab issue close <iid>` |
| Duplicate | `Duplicate` | `glab work-items update <iid> --status duplicate && glab issue close <iid>` |

Move the card **once** when work starts (`--status in-progress`). Closing the issue handles `Done`.
