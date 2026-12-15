+++
name = "spec-writing"
description = "Use for the template of a feature spec or an ADR, the execution plan rules, and the gate a spec passes to close."
+++

# Spec Writing

## When to use

| Artifact | For |
| --- | --- |
| **Feature spec** | A feature designed before code, ending in a linear execution plan. → `templates.md` |
| **ADR** | An architectural decision. → template below |

`{{command:spec}}` writes and closes the spec; `{{command:epic}}` publishes a closed spec to GitHub.

## Core rule — a spec is closed or it is not ready to publish

A **closed** spec has zero unresolved blocking ambiguity. Anything that cannot be decided now moves to
`Out of scope` with a short reason — it never stays as a `TBD`, a hedge, or an open `Risks` section.

Check this gate before moving `Status` to `closed`:

- No placeholder or hedge (`TBD`, `???`, "to be defined", "maybe", or their translations) and no unanswered
  question in the spec.
- Every decision that shapes behavior is written down in `Decisions`.
- Every numeric limit is a concrete number, and every user-facing or contract-critical message is a literal
  string in quotes.
- Only optional sections that apply to this feature are present — no `N/A` filler blocks.
- `Out of scope` draws a clear boundary.
- Every key behavior and meaningful failure path has a testable `Given / When / Then` scenario.
- `Execution plan` defaults to 1 issue; when split into sub-issues, every step justifies its boundary, follows
  a strict linear order (`1 → 2 → …`) with a green build at each step, counts consumers on moves or deletes,
  and covers all acceptance criteria.

When the repository has an SRS (`docs/product/requirements/`), technical detail that does not belong in the
SRS — field types, error codes, literal messages, numeric limits, and calls between parts — lives in the spec,
the header cites the requirement IDs it details, and roles align with `docs/product/requirements/permissions.md`.

## Feature spec

Read `templates.md` before writing a spec. Its scenarios follow the
[Gherkin reference](https://cucumber.io/docs/gherkin/reference/). When a flow crosses several building blocks
and call order matters, add a sequence diagram by loading `{{skill:diagrams}}` with {{capability:skill-tool}}.

Location: `docs/specs/<slug>.md` by default, or `docs/specs/<epic>/<feature>.md` when the repository already
groups specs by epic folder.

## ADR template → `docs/decisions/NNNN-<slug>.md`

Nygard's format, with `Alternatives considered` added.

Write an ADR when a choice shapes the architecture, is costly to reverse, or picks between real alternatives
(storage, protocols, key dependencies, cross-module rules). Skip ADRs for routine implementation details or
local refactors.

```markdown
# NNNN. <Title>

- Status: proposed | accepted | rejected | deprecated | superseded by NNNN
- Date: <YYYY-MM-DD>

## Context

The forces at play: problem, constraints, what must hold true.

## Decision

The choice, stated plainly.

## Consequences

What becomes easier, what becomes harder, what we accept.

## Alternatives considered

- Option — why rejected.
```

- Never edit an accepted ADR's decision in place. To reverse or amend it, write a new ADR, set the old one's
  status to `superseded by NNNN` with a link to the new file, and link the old ADR from the new one's
  `Context`.
- Number sequentially with four zero-padded digits (`0001`, `0002`, …). Never reuse a number, even when an ADR
  is `rejected`.
- Update `docs/decisions/README.md` in the same commit as any new or superseded ADR.
- An ADR conforms to — or explicitly amends — the repository's `Architecture` section.

## Acceptance criteria format

Lean `Given / When / Then` in the repository's doc language. Every scenario must assert an observable result.
Cover the happy path, meaningful alternatives, and real failure paths — do not invent padding scenarios for
trivial rules.

## Validation checklist

- [ ] The closed-spec gate passes line by line.
- [ ] Every acceptance scenario is owned by the single issue or by at least one step in `Execution plan`.
- [ ] When split into sub-issues, `Step` is numbered `1..N` in build order and `After` names only earlier step
      numbers, never prose.
- [ ] Any step that deletes or moves code states its consumer count in `Scope`.
- [ ] When the repository has an SRS or `docs/system/`, requirement IDs, permissions, and `System impact`
      match them.
- [ ] An ADR states context, decision, consequences, and alternatives, leaves prior accepted ADRs immutable,
      uses the next free number, and updates `docs/decisions/README.md`.

## Never do

- Write code from `{{command:spec}}` — design only.
- Invent a requirement, permission, message, or limit the user did not confirm.
- Publish a spec that is still `draft`.
- Split a feature into sub-issues when it fits cleanly in one delivery.
