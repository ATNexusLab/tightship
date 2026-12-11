+++
name = "code-audit"
description = "Method for auditing code or a diff: intent-first, materiality gate, validation, debt markers, and triage."
+++

# Code Audit

## 1. Inspect scope first, load only matching lenses

Inspect the target or diff **before** loading any lens skill. Skip any axis whose surface is untouched —
never load a skill just to hunt for findings. A skill is a lens, never a quota: zero findings on an axis
is a normal outcome.

Core axes (load each matching skill with {{capability:skill-tool}}):

- **sec** → `{{skill:security-audit}}`, when touching auth, input boundaries, state mutation, uploads,
  network, secrets, or dependencies.
- **perf** → `{{skill:performance-analysis}}`, when touching I/O, queries, loops over unbounded data,
  concurrency, or hot paths.
- **arch** → `{{skill:architecture-reading}}`, when adding modules or changing boundaries governed by
  `AGENTS.md` or ADRs. A departure the adopter decided is not a finding.
- **maint** → concrete maintainability hazards that hurt the next change: real duplication, dead code,
  hidden side effects, mixed responsibilities forcing unrelated changes together, abstractions with one
  caller, type-safety escapes breaking invariants, or misleading names that hide or contradict behavior.
  Pure maintainability items cap at **Medium** unless they cause a bug or break an invariant.

Conditional lenses (load with {{capability:skill-tool}} only when the target touches that surface):

- API contract (HTTP/RPC/GraphQL, webhooks, events) → `{{skill:api-design}}`
- Data layer (schema, migrations, queries) → `{{skill:database-design}}`
- UI surface (screens, components, forms, client routing) → `{{skill:frontend-architecture}}`
- Production artifact (containers, build/release workflows, deploy config, packaging) →
  `{{skill:production-artifact}}`

## 2. Read the intent first

Read only what governs the touched area: root and area `AGENTS.md`, and any relevant requirement, ADR,
spec, or linked issue. Behavior documented as intended is **not a finding**. If the decision itself looks
risky, report it as a **decision to review** citing its source, never as a bug.

## 3. Admission gate

A finding exists only when all three hold:

1. **Concrete scenario** in plain words: who does what, with what input, and what breaks. Jargon like
   IDOR or TOCTOU never stands in for the scenario.
2. **Material impact** in this project: broken behavior, exploitable security flaw, data loss or
   corruption, bottleneck at real project scale, explicit boundary violation, or a concrete `maint`
   hazard above. Excluded by default: speculative "what if in the future", defensive paranoia on trusted
   internal inputs, style preferences, and unmeasured micro-optimizations.
3. **Verified `path:line`** actually read in the target.

## 4. Consolidate and validate

Merge and dedupe across axes (tag each finding with every axis it hits) and rank by severity
(`Critical > High > Medium > Low`).

Validate in this session every Critical, High, and Medium finding returned by any investigator: read the
cited code and governing rules, using read-only checks on the target and a private copy if a check writes
files. Do not dispatch subagents during validation. Drop refuted findings; omit unproven ones and state
what evidence was missing.

## 5. Debt markers

List `shortcut:` markers in the target (`git grep -n "shortcut:"` or search the path if untracked) as
`file:line — limit — when to upgrade` (or `no trigger`). A marker is recorded debt, never a finding: do
not verify or count it with findings.

## 6. Report — triage table, then 1-by-1 for Critical/High

In the chat's language, with no unexplained jargon:

1. One line: count per severity, or `no findings`.
2. Short triage table (Critical, High, Medium): `#` · severity · axis · problem in one plain sentence ·
   `path:line`.
3. One line: `Decisions to review: N · Low: N · Refuted: N` (details only when asked), then debt markers
   one per line (or `no debt markers`).
4. Walk **Critical and High** findings **one at a time**: what happens (scenario) · why it matters ·
   where (`path:line` with snippet) · concrete fix and rough effort. Stop after each for the call:
   `fix now` · `issue` · `drop`.
5. **Medium** findings stay in the triage table — expand or act on them only when picked (e.g.,
   `fix 4`, `issue 5`, `explain 6`).
