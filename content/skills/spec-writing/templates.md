# Spec template

One modular template for any feature — UI, API, CLI, library, or refactor. Write the whole spec in the
repository's doc language (headings, status values, table columns, and `Given / When / Then` keywords).
Identifiers, routes, commands, tables, and columns stay in the repository's code language. When the
repository already has specs, reuse their wording for headings and statuses.

Include only the optional sections this feature actually has. Never pad a spec with `N/A` sections for
layers the feature does not touch.

Status lifecycle: `draft` → `closed` (`{{command:spec}}`, after the gate) → `published` (`{{command:epic}}`).

---

## Feature spec

````markdown
# <Feature title>

> **Status:** draft
> **Issue:** —
> **Requirements:** <FR-..., NFR-... — omit line when the repo has no SRS>

<2–4 lines: what changes, for whom, and why.>

## Decisions

Settled before implementation:

1. **<Decision>:** <chosen option and short reason.>

## Behavior & rules

Numbered, one per behavior. State exact numeric limits (never "a reasonable limit") and exact user-facing or
contract-critical strings in quotes.

1. **<Behavior name>:** <when it triggers, what the system does, and any exact message or error.>
2. **<Next behavior>:** <...>

<!-- Include ONLY the optional blocks below that apply to this feature. Drop the rest. -->

### Interface

Include when the feature has a screen, modal, form, or UI state. Link `docs/product/design/pages/<feature>/`
if a design exists.

| Field / Element | Type | Required / Enabled | Rule / Validation |
| --- | --- | --- | --- |
| `<label>` | <type> | <Yes / No / condition> | <source, domain, ordering, limit> |

| Action | Effect / Target | Enabling rule | Messages |
| --- | --- | --- | --- |
| `<button or trigger>` | <endpoint, navigation, failure behavior> | <condition or permission> | Success: "<literal>" · Error: "<literal>" |

### Contract

Include when the feature exposes or calls an HTTP endpoint, CLI command, job, or event.

- **Entry point:** `<method + route, CLI command, job, or event>` · **Auth:** `<role/permission or none>`
- **Input:** `<fields, types, required flags, validation — table or short schema>`
- **Output / Side effects:** `<response shape, status/exit codes, persistence, concurrency/transaction rules>`
- **Calls & events:** `<target, contract, timeout/failure behavior — omit when none>`
- **Errors:** `<code / status · exact condition · literal message>`

### Permissions

Include when access is gated by roles or privileges. Align with `docs/product/requirements/permissions.md`
when the repository has one.

| Role / Action | Permission | When denied |
| --- | --- | --- |
| <role or action> | `<PERMISSION>` | <blocked action, exact message, redirect or status> |

### System impact

Include when the feature changes global docs, architecture, data model, diagrams, or settles open questions
in the SRS. Recorded here so the implementation PR and `{{command:closeout}}` apply them when the code lands.

- **Architecture / Data model:** <affected building blocks, tables, or diagrams>
- **SRS / Open questions:** <question numbers settled or requirements touched>

<!-- End of optional blocks. -->

## Out of scope

- <What this spec deliberately leaves out, and where it belongs if deferred.>

## Acceptance criteria

Lean, testable `Given / When / Then` scenarios covering the happy path, meaningful alternatives, and real
failure paths.

### 1. <Scenario name>

```gherkin
Given <initial state>
When <action>
Then <observable result>
```

## Execution plan

<!-- Option 1 (default): Single issue — use whenever the feature fits in one cohesive review. -->

Single issue.

1. <First implementation step>
2. <Next implementation step>

<!-- Option 2: Split into sub-issues — use ONLY when size or delivery boundaries justify multiple issues. -->

| Step | Title | Scope | Done when | After |
| --- | --- | --- | --- | --- |
| 1 | <imperative title> | <files/area touched; consumer count if deleting or moving> | <observable check + scenario numbers> | — |
| 2 | <imperative title> | <...> | <...> | 1 |
````

---

## Writing the execution plan

`{{command:epic}}` publishes the Execution plan verbatim. Get the cut and the order right here before closing
the spec.

- **Default to 1 issue (no sub-issues).** If the feature fits in one cohesive review (roughly up to ~20 files,
  matching `{{skill:delivery}}`), keep it as a single issue. You may list ordered internal steps under
  `Single issue.` as an implementation guide, without spawning sub-issues.
- **Split into sub-issues only on a real delivery boundary:**
  1. The feature is too large to review in one sitting, or
  2. Parts merge or ship independently (separate PRs, distinct layers or services such as API and UI, or work
     split across people).
- **Keep the count minimal.** Use the fewest sub-issues that respect those boundaries. Never open a sub-issue
  for a micro-task or just to isolate one test scenario — multiple scenarios belong in the same delivery.
- **Strict linear sequence (`1 → 2 → 3 → …`):**
  - Order steps in the exact order they will be built.
  - Every step builds on the previous step and leaves the build and tests green — never jump forward and come
    back to fix an earlier step.
  - When several behaviors share a foundation (schema, shared contract, core refactor), put that foundation as
    **Step 1** instead of hiding it inside a vertical slice.
  - `After` carries step numbers only, never prose, and never points forward. Most steps point to `N - 1`.
    Only point two steps to the same earlier step when they have zero file overlap and can truly run in
    parallel.
- **Count consumers on moves and deletions.** Any step that deletes, renames, or moves existing code or files
  searches its callers, importers, and tests and writes the count in `Scope`.
- **Full coverage without padding.** Every acceptance scenario is covered by the single issue or by at least
  one step in the table.
