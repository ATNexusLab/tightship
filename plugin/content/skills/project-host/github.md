# GitHub

Mechanics for the `GitHub` scenario using the `gh` CLI and GitHub GraphQL API. Read alongside
[`SKILL.md`](SKILL.md).

## Discovery and bootstrap (`project` area)

Look before creating:

- `gh repo view --json nameWithOwner,defaultBranchRef,mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed`
- `gh project list --owner <owner>` and check linked projects (`gh api graphql` on `repository.projectsV2`).
  Never create a second project when one already serves the repository.
- `gh label list` and `git branch -r`.
- Branch protection (when checking conventions): `gh api repos/<owner>/<repo>/branches/<branch>/protection`.

Create or align:

- **Project:** titled after the repository and linked (`gh project create --owner <owner> --title <repo>`,
  `gh project link <number> --owner <owner> --repo <owner>/<repo>`).
- **Status:** single-select field with exactly `Backlog` (`GRAY`) · `Todo` (`GREEN`) · `In Progress`
  (`YELLOW`) · `In Review` (`BLUE`) · `Staging` (`ORANGE`) · `Done` (`PURPLE`). Read existing options via
  GraphQL (`options { id name color description }`). If all six match, leave the field alone. Otherwise call
  `updateProjectV2Field` passing every existing option's `id`, because `singleSelectOptions` replaces the
  whole list and drops Status from items whose option lost its `id`.
- **Sprint:** Iteration field via `createProjectV2Field` (`dataType: ITERATION`) with the agreed sprint
  length.
- **Estimate:** Number field via `gh project field-create <number> --owner <owner> --name Estimate`
  with `--data-type NUMBER`, holding `1`, `2`, `3`, `5`, or `8` points; reuse if present.
- **Labels:** `epic`, commit change types (`feat`, `fix`, `chore`, `docs`, …), `security-debt`, `tech-debt`,
  `requirement-change`, and `area:<module>`. Reuse existing labels and create only what was agreed.

Report the workflow settings the API cannot edit:

- "Item closed" → `Done`, and "Auto-archive items" with filter `is:closed`.
- Enable "Pull request linked to issue" → `In Review` only when `main` is the sole branch; with an integration
  branch, PRs rarely auto-link closing keywords and `gh project item-edit` sets `In Review` and `Staging`.

Validate with `gh project field-list <number> --owner <owner>`, `gh label list`, and `git branch -r`.

## Milestones and epics

- **Product milestone:** create with
  `gh api repos/<owner>/<repo>/milestones -f title="M<N> — <name>" -f description="<goal>"`. Close when every
  issue in it is closed: `gh api -X PATCH repos/<owner>/<repo>/milestones/<number> -f state=closed`.
- **Single issue:** update with `gh issue edit <n> --body-file <file>` or create with
  `gh issue create --title "<title>" --body-file <file> --label <labels> [--milestone "<title>"]`.
- **Split epic (parent + ordered sub-issues):**
  1. Create or update the parent epic.
  2. Create each sub-issue in strict linear order `1 → N`:
     `gh issue create --title "<title>" --body-file <file> --parent <epic>`
     (plus `--blocked-by <prev-numbers>` and `--label <labels>`; `--parent` attaches native sub-issues in
     order and `--blocked-by` records dependencies).
  3. Add the epic and then each sub-issue to the Project and capture the item IDs:
     `gh project item-add <number> --owner <owner> --url <issue-url> --format json`. It returns the existing
     item when the Project's automation has already added the issue.
  4. Set `Status` to `Todo` on each of them, and `Sprint` to the current iteration when present, via
     `gh project item-edit`.
  5. Place the cards by "Execution order" below: the epic, then each sub-issue after the previous one.

## Execution order

Mechanics for the rules of [`execution-order.md`](execution-order.md).

- **Read the order.** Items come in board order across all columns, so filter them by `Status`. Repeat with
  `after: "<endCursor>"` while `hasNextPage` is true. A view with nodes in `sortByFields` has an automatic
  sort.

  ```sh
  gh api graphql -f p=<project-id> -f query='query($p: ID!) { node(id: $p) { ... on ProjectV2 {
    views(first: 20) { nodes { name layout sortByFields(first: 5) { nodes { direction } } } }
    items(first: 100, orderBy: { field: POSITION, direction: ASC }) {
      pageInfo { hasNextPage endCursor }
      nodes { id
        fieldValueByName(name: "Status") { ... on ProjectV2ItemFieldSingleSelectValue { name } }
        content { ... on Issue { number title state parent { number }
          blockedBy(first: 50) { nodes { number state } } } } } } } } }'
  ```

- **Place a card** right below another one. Without `afterId` the card goes to the top of the board:

  ```sh
  gh api graphql -f p=<project-id> -f i=<item-id> -f a=<item-id-above> -f query='mutation($p: ID!, $i: ID!, $a: ID) {
    updateProjectV2ItemPosition(input: { projectId: $p, itemId: $i, afterId: $a }) { clientMutationId } }'
  ```

- **Set `Status` on every new card**, a Backlog one included: the "Item added to project" automation puts it
  in a status of its own, often `Todo`.
- **Insert a sub-issue between two others:** create it with `--parent <epic> --blocked-by <prev>
  --blocking <next>`, then drop the link it replaces with `gh issue edit <next> --remove-blocked-by <prev>`.
- **Order the native sub-issues,** with node IDs from `gh issue view <n> --json id`:

  ```sh
  gh api graphql -f e=<epic-id> -f s=<sub-issue-id> -f a=<sub-issue-id-above> -f query='mutation($e: ID!, $s: ID!, $a: ID!) {
    reprioritizeSubIssue(input: { issueId: $e, subIssueId: $s, afterId: $a }) { clientMutationId } }'
  ```

## Sprints and board cards

- **Read items:** `gh project item-list <number> --owner <owner> --limit 1000 --format json`
  (and `gh project field-list` for field and option IDs).
- **Set fields:** `gh project item-edit --project-id <pid> --id <item-id> --field-id <fid>` with:
  - `--single-select-option-id <opt-id>` for `Status` (`Backlog`, `Todo`, `In Progress`, `In Review`,
    `Staging`, `Done`)
  - `--iteration-id <iter-id>` for `Sprint`
  - `--number <points>` for `Estimate`
- **Card transitions during delivery:**
  - Start work on an issue → set `Status` to `In Progress`, and the parent epic's too when it is the first
    sub-issue to start.
  - Open PR → set `Status` to `In Review`.
  - Merge PR into integration branch → set `Status` to `Staging`.
  - Issue closed (release into `main`, or merge into `main` when sole branch) → native automation moves to
    `Done` (verify and set `Done` if automation did not fire).
- **Stale cards:** when checking open items at delivery start or `{{command:sprint}}`, compare each item's
  `Status` with its linked PRs (`gh pr list --state merged`) and issue state (`gh issue view`), and move any
  card left behind.

## Pull requests, reviews, comments, and merge

### Reviewing someone else's PR (`{{command:pr-review}}`)

- **Metadata:**
  `gh pr view <n> --json number,title,body,author,baseRefName,headRefName,isDraft,commits,files,closingIssuesReferences,mergeable,mergeStateStatus,statusCheckRollup,url`
- **Fetch without touching the working tree:**
  `git fetch origin --prune && git fetch origin +pull/<n>/head:refs/remotes/origin/pr/<n>`
  Use `PR=origin/pr/<n>`, `BASE=origin/<baseRefName>`, `MERGE_BASE=$(git merge-base $BASE $PR)`, and diff
  `git diff $MERGE_BASE $PR`. Read files with `git show $PR:<path>`.
- **Linked issues:** `gh issue view <id> --json title,body,state,closedByPullRequestsReferences`.
- **Open PR overlap:** `gh pr list --state open --json number,title,files` and `gh pr diff <m>`.
- **Checkout at end (only if working tree is clean):** `gh pr checkout <n>`.
- **Publish (only on user request, after exact text approval):**
  - Comment only: `gh pr review <n> --comment --body-file <file>`
  - Formal verdict (only when explicitly asked): `--approve` or `--request-changes` with `--body-file <file>`.

### Handling received review comments (`{{skill:delivery}}`)

- **Fetch review threads:** query GraphQL `repository.pullRequest(number: <n>).reviewThreads(first: 100)`
  for `id`, `isResolved`, `isOutdated`, `path`, `line`, and `comments(first: 20)` (`id`, `databaseId`,
  `author { login }`, `body`), plus top-level comments via `gh pr view <n> --json comments,reviews`.
- **Reply (only after user approves the exact text):**
  `gh api repos/<owner>/<repo>/pulls/<n>/comments/<comment-database-id>/replies -f body="<text>"`
  (or `gh pr comment <n> --body-file <file>` for top-level conversation).
- **Resolve thread (only after user approves):** GraphQL mutation
  `resolveReviewThread(input: { threadId: "<thread-node-id>" }) { thread { isResolved } }`.

### Merging (`{{skill:delivery}}`, only when user asks)

1. Check readiness:
   `gh pr view <n> --json state,isDraft,mergeable,mergeStateStatus,reviewDecision,statusCheckRollup,baseRefName,headRefName,closingIssuesReferences`
   - Stop if `statusCheckRollup` has any failing or pending required check, if `reviewDecision` is
     `CHANGES_REQUESTED` or `REVIEW_REQUIRED`, or if `mergeable` is `CONFLICTING`.
2. Check the repository's allowed merge method from `gh repo view` (`--merge`, `--squash`, or `--rebase`,
   matching the repository's convention).
3. Merge without deleting the branch automatically: `gh pr merge <n> --<method>` (ask separately before
   deleting the remote/local branch).
4. Verify linked issues and move their Project cards (`Staging` if merged to an integration branch; `Done` if
   the issue closed on `main`).
