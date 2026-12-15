+++
name = "epic"
description = "Publish a closed spec to GitHub as one issue or an epic with linearly ordered sub-issues"
argument-hint = "[path to the closed spec]"
invocation = "user"
+++

Publish the closed spec at {{capability:arguments}} to GitHub.

Load `{{skill:workflow}}` with {{capability:skill-tool}} and run its entry check for this command before
anything else; the report ends with its `Next:` line.

This command does not design. If the spec is not `closed`, stop and tell the user what `{{command:spec}}`
must finish first.

## 1. Gate — refuse an open or messy spec

Load `{{skill:spec-writing}}` with {{capability:skill-tool}}, read the spec, and verify in this order. Match
headings and status values by their role in `templates.md` in the repository's doc language. Stop on any
failure with the exact reason and do not partially publish:

- `Status` is `closed` and the closed-spec gate passes (no placeholders, hedges, or open questions).
- `Execution plan` exists: either a single issue or a non-empty ordered table where every row has `Step`,
  `Title`, `Scope`, `Done when`, and `After`.
- When split into sub-issues: `Step` is numbered `1..N` in linear order, every `After` entry names only
  earlier step numbers (never forward, never prose), every step deleting or moving existing code states its
  consumer count, and every acceptance scenario is covered.

## 2. Discover the repository's GitHub setup

- `gh repo view` — confirm the target repository.
- `gh label list` — reuse existing labels (apply `epic` only when publishing a parent epic with sub-issues,
  plus matching `area:*` or type labels). Never create a label without asking.
- Existing issue: check the spec header, `docs/product/roadmap/` (when present), and open issues. Reuse an
  existing issue for this feature if one exists; otherwise create a new one.
- GitHub Project (optional): check whether the repository is linked to a Project and inspect its `Status` and
  `Sprint` iteration fields. If there is no Project, skip Project placement without failing.

## 3. Build lean issue bodies

The spec is the single source of truth — never copy full Gherkin scenarios or field tables into GitHub. Write
bodies in the repository's doc language, reusing existing heading wording when the repository already has
issues. Titles are plain imperatives with no `[EPIC]` or `[1/3]` prefixes.

**Mode A — Single issue (default, no sub-issues):**

```markdown
<One sentence: what this delivers and to whom.>

**Spec:** `<path>`

## Scope
- <What goes in.>

## Out of scope
- <Copied concisely from the spec.>

## Steps
1. <Linear step — omit section when there is only one step.>
2. <...>

## Done when
<Concise verification summary citing the spec's acceptance criteria.>
```

**Mode B — Epic + ordered sub-issues (only when `Execution plan` splits into sub-issues):**

Parent epic:

```markdown
<One sentence: what this delivers and to whom.>

**Spec:** `<path>`

## Scope
- <Short summary of what the epic delivers.>

## Out of scope
- <Copied concisely from the spec.>

## Execution order
1. <Step 1 title>
2. <Step 2 title>
```

Each sub-issue:

```markdown
**Step <k> of <N>** · <After #<prev> / First step> · **Spec:** `<path>`

## Scope
<2–4 lines: what this step builds and the files/area it touches.>

## Done when
<Observable check that proves this step is green, citing the spec's scenario or rule numbers.>
```

Load `{{skill:prose-editing}}` with {{capability:skill-tool}} and pass the drafted issue bodies through it.

## 4. Preview everything and wait

Show the target repository, mode (single issue vs. epic + `N` sub-issues), every title, labels, full bodies,
and planned Project/board placement and order. Wait for explicit approval — nothing is created or edited on
GitHub before the user says so.

## 5. Publish in strict linear order

If any `gh` call fails, stop immediately and report what already exists. Never retry blindly or leave
duplicates behind.

**Mode A — Single issue:**

1. Update the existing issue (`gh issue edit <n> --body-file ...`) or create it
   (`gh issue create --title ... --body-file ... --label ...`).
2. When the repository has a Project: add the issue with
   `gh project item-add <project-number> --owner <owner> --url <issue-url> --format json`, set `Status` to
   `Todo`, and set `Sprint` to the current iteration when the Project has one.

**Mode B — Epic + sub-issues:**

1. Update the existing epic (`gh issue edit <epic> --body-file ...`) or create it
   (`gh issue create --title ... --body-file ... --label ...`). Leave the parent epic in `Backlog` (or out of
   `Todo`) when it has sub-issues, so only the actionable sub-issues appear in `Todo`.
2. Create each sub-issue strictly in order `1 → 2 → … → N`:
   `gh issue create --title ... --body-file ... --parent <epic> [--blocked-by <after-issue-numbers>] --label ...`
   `--parent` attaches real GitHub sub-issues in top-to-bottom order `1 → N`; `--blocked-by` records the
   sequential dependency whenever `After` names one or more earlier steps.
3. When the repository has a Project, place every sub-issue on the board in the same top-to-bottom visual
   order (`1 → N`):
   - Add each sub-issue in order with
     `gh project item-add <project-number> --owner <owner> --url <issue-url> --format json` and capture its
     Project item node ID (`item_1`..`item_N`).
   - Set each item's `Status` to `Todo` (and `Sprint` to the current iteration when present) via
     `gh project item-edit`.
   - Position the cards top-to-bottom using `gh api graphql` with `updateProjectV2ItemPosition`:
     - Move `item_1` to the top of the column (omit `afterId`, or pass an existing item's ID if placing below
       existing work).
     - For each `k` from `2` to `N`, call `updateProjectV2ItemPosition(input: { projectId, itemId: item_k,
       afterId: item_{k-1} })` so Step `k` sits directly below Step `k-1`.
   - Note that manual board order governs the column visually; if the Project view has an automatic sort
     active, mention it in the summary.

## 6. Close the loop

Update the spec in place: set `Status` to `published`, fill `Issue: #<n>`, and when split into sub-issues, add
an `Issue` column to the `Execution plan` table with each sub-issue number. Apply the contract's authorization
rule before committing.

Print the created or updated issue URL(s) in exact execution order (`1 → N`). Branch, commits, and PR follow
`{{skill:delivery}}`, loaded with {{capability:skill-tool}}.
