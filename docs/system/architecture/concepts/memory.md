---
covers:
  - crates/tightship/src/vault/**
  - crates/tightship/src/hook/**
  - plugin/content/vault-template/**
  - crates/xtask/src/build/harnesses/**
---

# Memory

**Milestone:** M1, epics #5 and #6; M3, epic #59

The memory layer is an option
([FR-MEM-10](../../../product/requirements/functional/memory.md#fr-mem-10)). With it on, a session works
with the adopter's vault, a git repository of curated notes in the folder the adopter set
([FR-MEM-09](../../../product/requirements/functional/memory.md#fr-mem-09)). The notes' format is in the
[data model](../../data-model/vault.md).

## The vault folder

The adopter sets the folder in the plugin's `vault_folder` setting, and no default exists. Claude Code hands
the setting only to hooks, so the session-start hook exports it, as `TIGHTSHIP_VAULT`, to the session's
environment file, which Claude Code runs before each command of the agent's shell. In Antigravity CLI
(M3, #59), `vault_folder` lives in `${PLUGIN_DATA}/options.toml`, and `tightship` reads it from
`${TIGHTSHIP_DATA}/options.toml` whenever `TIGHTSHIP_VAULT` is unset. With no folder set, or a folder that is
gone, the session starts with a line saying it has no vault, and the agent tells the adopter how to make one
with `tightship vault init <folder>`.

## The project's scope

A note belongs to one scope: a project's name or `all`. A session's scope is the name of its git repository's
top folder, lowercased. The session start finds the project in the hook's working directory, or, in a harness
that runs hooks in the plugin's folder, at the JSON pointer `TIGHTSHIP_PROJECT_POINTER` names in the hook's
input. When the vault has no folder of that name, the longest scope that prefixes it,
followed by `-` or `_`, is used instead, so `tightship-docs` reads the notes of `tightship`.

## What the session start lists

Only the pinned notes of the project's scope and of `all`, a one-line notice announcing the project's
waiting handoff by title, and, since M3 (#118), the project's debts, within 9,000 characters. Keeping the
handoff body out of session start avoids duplicating it when claimed and leaves the 9,000-character budget
for debts and pinned notes (#198). A debt is a note of the project's scope tagged `to-repo`, listed with the
file its `**Moves to:**` line names, ahead of the pinned notes. Every other note is reached by
`tightship vault search`. The rest of the vault is counted in one line, so the agent knows a search may find
more. Since #193, a last line asks for a lint when the whole vault was not linted in the last 30 days.

| Source | Memory context | Export of the vault folder |
| --- | --- | --- |
| `startup`, `clear`, `compact` | Printed | Yes |
| `resume`, `fork` | Not printed: the context already holds it | Yes |

## The checkpoint

A reminder to record what the session learned, printed once after each compaction
([FR-MEM-02](../../../product/requirements/functional/memory.md#fr-mem-02)). No harness hook adds text
before a compaction, so the checkpoint comes right after it (in Claude Code, which fires `SessionStart`
on `compact`). Until M3 (#118) it also came on every 10th prompt, which pushed the agent to write notes
nobody asked for.

## The sync

`tightship vault sync` records the vault's changes in a commit, rebases them on the vault's git remote, and
pushes ([FR-MEM-11](../../../product/requirements/functional/memory.md#fr-mem-11)). A note written on two
machines with the same id is renumbered on the machine that syncs last, and every link to it follows. The
binary resolves one conflict only, on the date of the last lint, by keeping the later date (#193). On any
other it leaves the rebase where git stopped it and names the next step, and the command `sync` has the agent
resolve it and sync again. Nothing syncs from a hook: the only network a
hook starts is the self-update of [ADR
0003](../../../decisions/0003-the-plugin-updates-itself-from-github-releases.md), which never touches the
vault.

Since M3 (#118), after the rebase and before the push, the sync removes each note past its lifetime: a `gotcha`
or `project` that the user did not state and that is not pinned, 30 days after its `updated`
([FR-MEM-12](../../../product/requirements/functional/memory.md#fr-mem-12)). Each link to it becomes
plain text. Then it rewrites the plugin's block of the vault's `AGENTS.md` to the installed template and
leaves the rest of the file alone, except for the copy of the rules a vault created before the block held
([FR-MEM-13](../../../product/requirements/functional/memory.md#fr-mem-13)). Each step is its own commit,
so the vault's history keeps what was removed.

## One fact, one note

Since #193, the binary compares titles by their character trigrams, which holds across languages and word
forms. `tightship vault new` writes nothing when a note in reach has a title alike, until the agent states
the fact is distinct ([FR-MEM-04](../../../product/requirements/functional/memory.md#fr-mem-04)), and the
lint reports two alike in one scope, along with large, unrevised, and misplaced notes
([FR-MEM-05](../../../product/requirements/functional/memory.md#fr-mem-05)). The closeout lints the
project's scope; only a lint of the whole vault resets the session start's 30-day notice.

## The handoff

The one note per scope that carries a session's state to a fresh session — to reset a long session on the
same machine or continue on another machine, OS, or harness
([FR-MEM-06](../../../product/requirements/functional/memory.md#fr-mem-06),
[FR-MEM-07](../../../product/requirements/functional/memory.md#fr-mem-07), M1, #6; revised in #198). The
command `handoff release` has the agent write its seven Markdown sections (goal and plan, done and verified,
decisions and constraints, context and dead ends, next steps, open questions and risks, and repo and
environment state); `tightship vault handoff release` validates them, writes the note, and removes the
scope's earlier handoffs, and the sync pushes it. The command `handoff claim` syncs, has
`tightship vault handoff claim` print the full body once and remove every handoff of the scope, syncs again,
and checks named commits locally (fetching only if one is missing) plus the branch and working tree before
summarizing and waiting for confirmation. The project's repository is only read. With memory off, the command
says so and runs nothing; it reads the option through `{{option:memory}}`.

Every rule and message: the [epic #5 spec](../../../specs/memory/keep-the-vault.md), the
[epic #6 spec](../../../specs/handoff/hand-off-the-session.md), and the
[epic #59 spec](../../../specs/antigravity-cli-plugin/antigravity-cli-plugin.md).
