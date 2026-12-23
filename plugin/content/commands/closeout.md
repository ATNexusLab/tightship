+++
name = "closeout"
description = "Before a delivery is handed over, check what gates do not: docs, traceability, deferred work, memory, and prose"
argument-hint = "[optional scope note]"
+++

Run the closeout for the delivery in progress (scope note, when given: {{capability:arguments}}), after its
gates are green and it has been run and observed, and before its diff is handed over. The delivery owns the
gates and run-to-verify, so neither repeats here. The closeout commits nothing. Report each item that applies
as done at a path or deferred to the issue that owns it; leave out any item that does not apply.

Load `{{skill:workflow}}` with {{capability:skill-tool}} and run its entry check for this command before
anything else; the report ends with its `Next:` line.

Discover the repository's tooling, commands, and conventions from its own config instead of assuming a stack
or a workflow layout.

## 1. Docs upkeep — always

Load `{{skill:technical-writing}}` with {{capability:skill-tool}} and use it as the lens, including its
first question: whether a doc should exist at all.

Run `tightship docs affected`. It names every doc whose `covers` front matter matches a file this diff
changes (staged, unstaged, or untracked); for a branch already committed, pass
`--base <integration branch>`. Record `still holds` or `outdated` for each doc it names. An outdated doc
under `system/`, `presentation/`, `product/design/`, or `guides/` is realigned now: run `{{command:docs}}` with
its group, loaded with {{capability:skill-tool}}. It asks for approval before writing, and its changes stay in
this delivery's diff.

Check what `covers` cannot see, limited to paths that exist in this repository:

- Public contract or setup/run commands changed (API, CLI, env, schema)? → update `README.md`, and
  `{{command:docs}}` with `guides` or `system`.
- Architectural decision made? → `{{command:spec}}` an ADR in `docs/decisions/`.
- Screen, brand, or design token changed? → `{{command:docs}}` with `design`.
- Role actions or a business process changed? → report what changed and name `{{command:requirements}}` for
  the user to run; only the user starts it.

## 2. Traceability

Load `{{skill:delivery}}` with {{capability:skill-tool}} to check its naming and sizing rules.

- The work links to an issue, and the chain holds: spec → issue (or epic → sub-issue when split) → branch and
  any commits made, citing requirement IDs when the repository has an SRS.
- When this repository tracks work in a Project, the issue's Status matches reality and it sits in the
  current `Sprint`.

Leave this item out when the repository uses no issue tracker.

## 3. Deferred work and debt

Fix what this delivery built; defer only what it did not create, such as a pre-existing problem outside the
task or work held back by a limitation or an explicit call. A deliberate trade-off with mitigations goes into
an ADR or `AGENTS.md`, never into debt.

Report every deferred item, whether deferred explicitly or raised and left unanswered. When this delivery
defers something, or when the diff touches a security surface, and the repository uses an issue tracker:

- Search the backlog and report each deferred item with the issue that already owns it (often the next
  delivery, named by its spec) or with none.
- When the diff touches a security surface, review open `security-debt` issues touching this area.
- A deferred item becomes a new issue, or a comment on an existing one, only on the user's word: label
  security findings `security-debt` (surface, risk, fix) and other deferred work `tech-debt`. Report every
  issue opened or updated.

Leave this item out when nothing is deferred and no open `security-debt` touches the diff.

## 4. Memory

Memory is `{{option:memory}}` for this plugin. When that reads exactly `false`, or when
`tightship vault path` fails, leave this item out. Facts go to the vault as they appear; this step checks
that nothing durable from the session went unwritten:

- Read the vault's `AGENTS.md`, walk the session through its Write gate, and write what qualifies with
  `tightship vault new`.
- Sweep the harness's own per-project memory as that file's Lint section says.
- Run `tightship vault lint --scope <scope>`, using the project's scope from session start, and fix what it
  reports; a delete waits for the user's ok.

## 5. Prose — always

Load `{{skill:prose-editing}}` with {{capability:skill-tool}} and pass through it every text this delivery
wrote for people: docs, READMEs, skill or command text, UI copy, and any commit message or PR body the user
asked for. Leave this item out when the delivery wrote no such text.

## Output

```text
Closeout:
- Docs:         [per doc `docs affected` named: still holds / realigned by docs <group>; others: <command> run, or named for the user]
- Traceability: [issue #n · branch · commits, if any · Project Status/Sprint ok]
- Deferred:     [issues #… / filed #… (security-debt | tech-debt) / unowned: <item>]
- Memory:       [promoted <note> / nothing durable] · lint [clean / <n> fixed / <n> await the user]
- Prose:        [done at <paths>]
- Next:         [read the diff at <paths>; then <command or skill> — why]
```

Do not hand the delivery over until this block is produced with no failing item.
