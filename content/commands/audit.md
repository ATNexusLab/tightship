+++
name = "audit"
description = "Full audit of a path or the current diff — security, performance, architecture, organization, maintainability"
argument-hint = "[path, module, or 'diff' — defaults to the working diff] [--only sec|perf|arch|maint]"
+++

Run a full audit on: {{capability:arguments}} (if empty, audit the current working diff via `git diff`).

Audit the target in this session, one selected axis at a time, each with its lens skill loaded first.
`--only <axis>` restricts the run to the named axes. By default, all four run.

Delegating pays only on a target large enough that investigators working in parallel save more than they
spend, since each one rereads the target and the docs that govern it. On such a target, propose it before
starting: a table with one row per investigator, giving its axis, the agent type described as
{{capability:general-agent}}, the model, the effort, and the estimated tokens, input and output. Wait for
my word, and without it audit in this session. With it, dispatch the approved read-only investigators
**in parallel, in one message**, all on the same target: my word is the request that starts them. Each
investigator loads its lens skill first and reports findings.

If the harness limits concurrent subagents, collect the completed reports, close those investigators,
and dispatch the remaining axes as slots free up. Start consolidation after each delegated axis has
returned its own investigator's report. If the harness prevents a dispatch, audit that axis in this
session.

| Axis | Lens |
| --- | --- |
| **sec** | `{{skill:security-audit}}` — map each touched surface to its threat cases (auth, input/output, mutation/state, uploads, network, crypto/secrets, dependencies). |
| **perf** | `{{skill:performance-analysis}}` — all three layers: frontend (critical path, interaction cost, what ships), backend (serial I/O, work inside the request, timeouts and retries), database (query count per row, plan at real volume, pool and lock waits). Evidence over speculation; no premature optimization. |
| **arch** | `{{skill:architecture-reading}}` — the repo `AGENTS.md` Architecture section, read as the current shape, and its ADRs: each file that departs from it is a divergence, reported with the place it departs, for me to decide. A departure I decided is not a finding. |
| **maint** | Organization and maintainability against the shape the code already has: duplication, mixed responsibility, god-objects, dead code, hidden behavior, speculative abstraction, type-safety escapes, opaque names. |

**Conditional lenses.** Four more skills load when the target calls for them:

- **API contract** (HTTP/RPC endpoints, a GraphQL schema, webhook or event payloads) → **sec** and
  **arch** also load `{{skill:api-design}}` and judge the contract itself: authz per endpoint,
  unknown-field rejection, error shape and leakage, bounded collections, idempotency and concurrency,
  breaking changes inside a version.
- **Data layer** (schema, migrations, or the code that queries them) → **sec**, **perf**, and **arch** also
  load `{{skill:database-design}}`: invariants left to application code, predicates that can yield `NULL`, tenancy
  and privileges, indexes that no access pattern matches, and migrations that break the running version.
- **UI surface** (screens, components, forms, client-side routing) → **sec** and **maint** also load
  `{{skill:frontend-architecture}}`: rules enforced only on the client, secrets past the server/client boundary,
  remote data copied into global state, shareable view state missing from the URL, async surfaces without
  all four states, and keyboard or focus gaps.
- **Production artifact** (a container file, a build or release workflow, a deploy config, a packaging
  manifest) → **sec** and **maint** also load `{{skill:production-artifact}}` and report a development
  dependency in the artifact, a missing or open ignore file, and a single step that builds and runs.

A skill is the lens, never the ceiling: a real problem outside its checklist counts, under the same
admission gate as everything else.

## Read the intent first

Before judging anything, read what governs the target: the root and area `AGENTS.md`,
`docs/product/requirements/`, `docs/decisions/`, the spec of the feature the target belongs to, and the
issue it is linked to. Behavior one of them states as intended is **not a finding**. If the decision
itself looks risky, it is reported as a **decision to review**, citing its source, never as a bug.

## Admission gate

A finding exists only with:

- a **concrete scenario** in plain words: who does what, with what input, and what goes wrong;
- a `path:line` the agent actually read.

A risk that cannot be written as a scenario is not a finding. A term like IDOR or TOCTOU never stands
in for the scenario. **Zero findings on an axis is a valid result**, reported as such.

Each finding is written as: severity (**Critical / High / Medium / Low**) · `path:line` ·
scenario · why it matters in this project · concrete fix · rough effort · the decision doc it checked.

## Consolidate

Merge the findings of every axis into one ranked list, deduped (the same code often trips more than one
axis — keep it once, tagged with every axis it hits). Rank by severity across axes, not per-axis.

Validate in this session every finding an investigator returned, except Low ones. Read the cited code and
the rules that govern it, and check whether the concrete scenario follows from the evidence. Use
read-only checks on the target and a private copy for any check that writes files. Do not dispatch
subagents during validation. Discard refuted findings. When the evidence is insufficient, report
what is missing and omit those findings from the confirmed totals. Low findings appear only as a count.

For each surviving finding, search the backlog via `gh` for an issue that already owns it.

## Debt markers

List every `shortcut:` marker in the target yourself, while any investigators run:
`git grep -n "shortcut:"` over it, or a search of the path when it is not tracked. Each one becomes a line
`file:line — the limit — when to upgrade`, with `no trigger` in place of the last part when the marker
names none. A marker is debt already written down, never a finding: it is neither verified nor counted with
the findings.

## Report — short, then one at a time

In the chat's language, with no jargon the scenario does not explain:

1. One line: the count per severity, or "no findings".
2. A triage table: `#` · severity · the problem in one plain sentence · `path:line` · owning issue
   (`#N` or `—`).
3. One line: `Decisions to review: N · Low: N · Refuted: N`. Their detail comes only when I ask.
   Then the debt markers, one per line, or "no debt markers".
4. **Finding 1 of N** in detail: what happens (the scenario) · why it matters · where (`path:line` with
   the snippet) · the fix and its effort.
5. Stop and wait for my call on it: fix now · issue · drop. Then the next finding, the same way.

## After the report

Nothing is fixed and nothing is filed until I decide — a comment on an existing issue counts as filing.

- What I send to a fix follows `{{skill:delivery}}` (tests first where it matters).
- A finding in code this session built is fixed, never sent to an issue: it is not debt.
- What I send to an issue: security findings → labeled `security-debt` (surface · risk · fix ·
  severity); the other axes → labeled `tech-debt`, same shape.
- A deliberate trade-off written down with its mitigations is not debt: an architectural one is an ADR, any
  other goes to the doc it concerns or the repository's `AGENTS.md`.
- Once every finding has my call, summarize: fixed vs deferred (with issue numbers), broken out per axis.

If a finding needs an architectural change, flag it for my call, and offer in one line to record the
decision in an ADR through `{{command:spec}}`.
