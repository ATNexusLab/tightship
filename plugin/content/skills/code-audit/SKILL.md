+++
name = "code-audit"
description = "Method for auditing code or a diff: the work under audit, an area ledger, find then refute, and a one-screen report."
+++

# Code Audit

One method behind `{{command:audit}}` and `{{command:pr-review}}`. It runs in this session: no subagent
is dispatched unless the user asks for one.

## 1. The work under audit

What the work built is decided by git, never by memory of the session: a cleared session still owns what it
committed.

- **A branch:** `git diff $(git merge-base <integration> HEAD)` plus untracked files. The integration
  branch is the one the root `AGENTS.md` names, otherwise the remote's default branch.
- **On the integration branch itself:** the commits not pushed yet (`@{u}..HEAD`) plus the working tree.
- **A PR:** its diff, as `{{command:pr-review}}` computes it.
- **A path the user names:** the path is the target; the work is still the set above, which decides where
  each finding goes in [step 7](#7-after-the-report).

A line inside the work belongs to it, even if the work only touched it.

## 2. The ledger

Open `ledger.md` in a working folder under the system's temporary folder: `tightship-review-<pr>/` for a
PR, `tightship-audit-<target>/` otherwise. Never inside the repository.

1. List the areas of the target (a module, a layer, or a folder that changes together), each `pending`.
2. Audit one area at a time with steps 3 to 5, write its result to the ledger, and mark it `done`: the
   findings kept, each with how it was confirmed; the candidates refuted, with the reason; and what was
   covered and what was skipped.
3. After a context compaction, read the ledger and continue from the next `pending` area. Never reread an
   area marked `done`.
4. The report is built from the ledger.

## 3. Read the intent

Read only what governs the area: root and area `AGENTS.md`, and the requirement, ADR, spec, or issue that
covers it. Behavior documented as intended is not a finding. A decision that itself looks risky is a
**decision to review**, citing its source.

## 4. Find candidates

Go through the checklist of each axis in [axes.md](axes.md) whose surface the area touches. An untouched
axis is skipped and named in the coverage. Load a lens skill with {{capability:skill-tool}} only when the
area touches its surface for real, as `axes.md` says. A lens is never a quota: an axis with zero findings is
a normal result.

Each candidate needs a scenario in plain words (who does what, with what input, and what breaks) and the
`path:line` read in the target.

## 5. Refute each candidate

Try to break every candidate before it is kept. Read the callers, the tests that cover the path, the guard
before it, and the rule that governs it. Then:

- **Refuted:** a caller, guard, test, or documented decision makes the scenario impossible or intended. It
  leaves, with the reason in the ledger.
- **Confirmed:** the path is followed end to end and nothing stops it. It stays, with one line on how it
  was confirmed: what was read and what was missing.
- **Not proven:** neither. It leaves, counted, with the missing evidence in the ledger.

**Out before refuting**, always:

- what was already there before the work (counted as *pre-existing*);
- what the linter, the type checker, or CI already catches;
- style, naming taste, and nitpicks, except the comments, the naming defects, and the organization the `maint`
  axis covers;
- lines the work did not touch, unless the work made them reachable;
- "what if in the future", with no path today;
- paranoia about trusted internal input.

Severity: `Critical > High > Medium > Low`, each with its precondition. A `maint` finding caps at Medium
unless it causes a bug or breaks an invariant.

## 6. Report

In the chat's language, one screen, no jargon the scenario does not explain:

1. **Coverage**, up to 4 lines: the axes run and why, the surfaces checked, and what was skipped.
2. **Findings**, one table row each for Critical, High, and Medium: `#` · severity · axis · the problem in
   one plain sentence · `path:line`. None → `no findings`.
3. One line of counts: `Low: N · Pre-existing: N · Refuted: N · Not proven: N · Decisions to review: N`.
   Counts only: none of these is listed or described here.
4. `shortcut:` markers in the target (`git grep -n "shortcut:"`), one per line as `file:line — limit —
   when to upgrade`. A marker is recorded debt, never a finding.

Nothing more is printed until the user asks. On demand, from the ledger:

- `open <n>` or `next`: the scenario, the snippet at `path:line`, how it was confirmed, the fix (for a finding
  on organization, the proposed split), and its rough effort.
- the detail of any count: the Low findings, the pre-existing ones, the refuted candidates and why.
- `verify <n>`: dispatch `{{agent:adversarial-verifier}}` on that one finding.

The user decides in one message for any number of findings (`fix 1,3 · issue 2`). The report never stops
to wait for a call on each finding.

## 7. After the report

- **A finding inside the work is fixed now**, on any axis: never dropped, never filed. The fix follows
  `{{skill:delivery}}`, loaded with {{capability:skill-tool}}.
- **A finding outside the work becomes an issue**, only after the user approves the list. Load
  `{{skill:project-host}}` with {{capability:skill-tool}} and search open issues first to avoid duplicates;
  label `security-debt` for `sec`, `tech-debt` for the rest (surface · risk · fix · severity).
- **A deliberate trade-off** with its mitigations goes to an ADR via `{{command:spec}}` (architectural) or
  to `AGENTS.md` or the governing doc, never to debt.

Once every finding has its destination, summarize per axis: fixed, filed (with issue numbers), recorded.
