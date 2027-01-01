# GitLab

Shared mechanics for `GitLab Free` and `GitLab Premium` using the `glab` CLI and GitLab APIs. Read alongside
[`SKILL.md`](SKILL.md) and either [`gitlab-free.md`](gitlab-free.md) or
[`gitlab-premium.md`](gitlab-premium.md).

## Detecting the plan

Do not rely on `glab api namespaces/<group>` alone — its `plan` field can return `null`. Check whether the
top-level group exposes the `Epic` work item type via GraphQL:

```sh
glab api graphql -f query='query { group(fullPath: "<top-level-group>") { workItemTypes { nodes { name } } } }'
```

- `Epic` present → `GitLab Premium`
- `Epic` absent → `GitLab Free`

Note that `glab work-items` is marked experimental in `glab`; if a subcommand or flag is rejected by an older
CLI version, use the equivalent `glab api graphql` mutation or `glab issue` command without dropping native
features. If GitLab rejects a feature because the group's plan does not include it, **stop** and report that
the `Project host` line in `AGENTS.md` is outdated.

## Discovery and common bootstrap (`project` area)

Look before creating:

- `glab repo view --output json` — inspect `path_with_namespace`, `default_branch`, and `merge_method`
  (`merge`, `rebase_merge`, or `ff`).
- `glab issue board view` — check existing project boards.
- `glab label list` and `git branch -r`.
- Branch protection: `glab api projects/:fullpath/protected_branches`.

Common labels (reuse existing, create only what was agreed with `glab label create`): commit change types
(`feat`, `fix`, `chore`, `docs`, …), `security-debt`, `tech-debt`, `requirement-change`, and `area:<module>`.

**Board visibility (`isFilterableBoardView`):** on GitLab, Issues appear as board cards (`true`), while Epics
and Tasks do not (`false`).

## Execution order

Mechanics for the rules of [`execution-order.md`](execution-order.md). Backlog and Todo share one board list,
so the sprint's items sit above the Backlog's. A new issue enters at the bottom of that list.

- **Read the order** of the board's cards; a card is a row whose `issue_type` is `issue`:
  `glab api "projects/:fullpath/issues?state=opened&order_by=relative_position&sort=asc&per_page=100"`
  (add `--paginate` past 100). GitLab boards always use this manual order.
- **Place a card** between two others. The parameters take global `id`s, not `iid`s, and `move_before_id` is
  the issue that ends up **above** this one; pass one of them at either end of the list:

  ```sh
  glab api -X PUT projects/:fullpath/issues/<iid>/reorder -f move_before_id=<id-above> -f move_after_id=<id-below>
  ```

- **Order the child items** of an epic. GitLab puts each new child **first**, so children created `1 → N`
  are listed `N → 1`: after creating them, place each one after the previous, then read them back.

  ```sh
  glab api graphql -f i=<child-id> -f a=<child-id-above> -f query='mutation($i: WorkItemID!, $a: WorkItemID!) {
    workItemsHierarchyReorder(input: { id: $i, adjacentWorkItemId: $a, relativePosition: AFTER }) { errors } }'

  glab api graphql -f p=<namespace-path> -f i=<parent-iid> -f query='query($p: ID!, $i: String!) {
    namespace(fullPath: $p) { workItem(iid: $i) { widgets { ... on WorkItemWidgetHierarchy {
      children(first: 100) { nodes { id iid title } } } } } } }'
  ```

- **Insert a child between two others:** link it to both, and remove the link it replaces with
  `glab api -X DELETE projects/:fullpath/issues/<iid>/links/<issue_link_id>`, the `issue_link_id` read from
  `glab api projects/:fullpath/issues/<iid>/links`.

## Card transitions and closing automation

- Move the card **once**, when work starts (by `gitlab-free.md` or `gitlab-premium.md`).
- Keep `Closes #<n>` in the merge request description. GitLab's closing keyword acts when the MR merges into
  the default branch (`main`).
- With an integration branch, `In Review` is in-progress with an open MR and `Staging` is in-progress with
  the MR already merged into the integration branch. `{{command:sprint}} close` reads `Staging` from merged
  MRs: `glab mr list --state merged --target-branch <integration-branch> --output json`.
- At delivery start or `{{command:sprint}}`, compare open in-progress items against merged MRs and closed
  issues, and fix any card left behind by merges on the web UI.

## Merge requests, reviews, comments, and merge

### Reviewing someone else's MR (`{{command:pr-review}}`)

- **Metadata:** `glab mr view <n> --output json` — inspect `iid`, `title`, `description`, `author`,
  `target_branch`, `source_branch`, `draft`, `detailed_merge_status`, `has_conflicts`, `head_pipeline`, and
  `web_url`. Check `detailed_merge_status` before relying on `has_conflicts`.
- **Fetch without touching the working tree:**
  `git fetch origin --prune && git fetch origin +merge-requests/<n>/head:refs/remotes/origin/mr/<n>`
  Use `PR=origin/mr/<n>`, `BASE=origin/<target_branch>`, `MERGE_BASE=$(git merge-base $BASE $PR)`, and diff
  `git diff $MERGE_BASE $PR`. Read files with `git show $PR:<path>`.
- **Linked issues:** `glab mr issues <n>` and `glab issue view <id>`.
- **Open MR overlap:** `glab mr list --state opened --output json` and `glab mr diff <m>`.
- **Checkout at end (only if working tree is clean):** `glab mr checkout <n>`.
- **Publish (only on user request, after exact text approval):**
  - Comment only: `glab mr note <n> -m "<approved text>"` (or `glab mr note create <n>`).
  - Formal approve (only when explicitly asked): `glab mr approve <n>`.
  - Request changes (only when explicitly asked): post the approved review text via `glab mr note <n>` and,
    on plans that support reviewer change-requests, flag it if the user asks.

### Handling received review comments (`{{skill:delivery}}`)

- **Fetch open threads:** `glab mr view <n> --unresolved` or
  `glab api projects/:fullpath/merge_requests/<n>/discussions` (filter unresolved `resolvable: true`
  discussions with `resolved: false`).
- **Reply (only after user approves the exact text):**
  `glab api -X POST projects/:fullpath/merge_requests/<n>/discussions/<discussion-id>/notes -f body="<text>"`
  (or `glab mr note <n> -m "<text>"` for a top-level comment).
- **Resolve discussion (only after user approves):**
  `glab mr note resolve <n> <discussion-id>` (or
  `glab api -X PUT projects/:fullpath/merge_requests/<n>/discussions/<discussion-id> -f resolved=true`).

### Merging (`{{skill:delivery}}`, only when user asks)

1. Check readiness: `glab mr view <n> --output json` and `glab mr approvers <n>`.
   - Stop if `draft` is `true`, if `head_pipeline.status` is failing or still running, if required approvals
     are missing, or if `has_conflicts` is `true` / `detailed_merge_status` is not `mergeable`.
2. Respect the project's configured `merge_method` from `glab repo view --output json` (`merge` by default;
   pass `--rebase` or `--squash` only when the repository's config or convention calls for it).
3. Merge without deleting the source branch automatically:
   `glab mr merge <n> --auto-merge=false --yes` (do not pass `-d` / `--remove-source-branch`; ask separately
   before deleting the branch).
4. Verify linked issue state and board card (if merged to the default branch, confirm the issue closed and
   its card reached `Done`).
