+++
name = "epic"
description = "Publish a closed spec to the project host as one issue or an epic with linearly ordered sub-issues"
argument-hint = "[path to the closed spec]"
invocation = "user"
+++

Publish the closed spec at {{capability:arguments}} to the project host.

Load `{{skill:project-host}}` with {{capability:skill-tool}} before anything else.

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: `{{skill:grilling}}` on
the first issue. The next step is named, never started: no command runs the next one by itself.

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

## 2. Discover the repository's host setup

Use `{{skill:project-host}}` for the repository's scenario:

- Confirm the target repository and scenario (`GitHub`, `GitLab Free`, or `GitLab Premium`).
- Inspect existing labels and reuse them (apply `epic` when the scenario uses it for parent epics, plus
  matching `area:*` or type labels). Never create a label without asking.
- Existing issue: check the spec header, `docs/product/roadmap/` (when present), and open issues. Reuse an
  existing issue for this feature if one exists; otherwise create a new one.
- Board and sprint setup (optional): inspect the board and current sprint when configured. If none is set up,
  skip board placement without failing.

## 3. Build lean issue bodies

The spec is the single source of truth — never copy full Gherkin scenarios or field tables into the host.
Write bodies in the repository's doc language, reusing existing heading wording when the repository already
has issues. Titles are plain imperatives with no `[EPIC]` or `[1/3]` prefixes.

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

**Mode B — Epic + ordered sub-issues (only when `Execution plan` splits into sub-issues):** read
[`sub-issues.md`](epic/sub-issues.md) for the bodies, and for how to publish them in section 5.

Load `{{skill:prose-editing}}` with {{capability:skill-tool}} and pass the drafted issue bodies through it.

## 4. Preview everything and wait

Show the target repository, host scenario, mode (single issue vs. epic + `N` child items), every title,
labels, full bodies, and the planned board order, with the queued cards the new ones land
below. Wait for explicit approval — nothing is created or edited on the host before the user says so.

## 5. Publish in strict linear order

Execute every host call by `{{skill:project-host}}`. If any call fails, stop immediately and report what
already exists. Never retry blindly or leave duplicates behind.

**Mode A — Single issue:**

1. Update the existing issue or create it with its labels.
2. When a board and sprint are configured: add the issue to the board in `Todo`, assign it to the current
   sprint, place its card, and check the order, per `{{skill:project-host}}`'s "Execution order".

**Mode B — Epic + child items:** by `Publishing` in [`sub-issues.md`](epic/sub-issues.md).

## 6. Close the loop

Update the spec in place: set `Status` to `published`, fill `Issue: #<n>`, and when split into sub-issues, add
an `Issue` column to the `Execution plan` table with each sub-issue number. Apply the contract's authorization
rule before committing.

Print the created or updated issue URL(s) in exact execution order (`1 → N`). Branch, commits, and PR follow
`{{skill:delivery}}`, loaded with {{capability:skill-tool}}.
