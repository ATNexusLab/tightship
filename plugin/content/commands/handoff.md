+++
name = "handoff"
description = "Release this session's work as a handoff, or claim the one waiting — to reset a long session or switch machine, OS, or harness mid-task"
argument-hint = "release | claim"
invocation = "user"
+++

Run the handoff step for this project: {{capability:arguments}}

A handoff is the one vault note that carries a session's state to a fresh session — on this machine (to clear
a heavy context instead of compacting repeatedly) or on another machine, OS, or harness. One per project
scope, replaced on release and removed on claim. `tightship vault handoff` writes and removes it,
`tightship vault sync` carries it across machines, and this command writes its text and checks the
repository.

Memory is `{{option:memory}}` for this plugin. When that reads exactly `false`, tell the user "Memory is off,
so this project has no vault to hand off through. Turn the memory option on and start a new session to use
it." and stop. When the argument is neither `release` nor `claim`, tell the user "Run the handoff command with
`release` or `claim`." and stop.

The project's repository is only read, never changed: no commit, push, stash, or checkout. Its approval
stays with the user.

## release

1. Read the repository: `git branch --show-current`, `git status -sb`, `git stash list`, and the commits not
   on the remote, `git log --oneline @{upstream}..`, or every commit of the branch when it tracks no remote
   branch.
2. Write the body from the session, in English like every vault note, with enough detail for a fresh session
   to continue without re-exploring the codebase or re-asking settled questions. Every one of the seven
   headings below is required by the binary; write `none` when a section does not apply:

   ```markdown
   ## Goal & plan
   <what the work is for, the issue, spec, or PR it follows, and where we are in the plan or grilling>

   ## Done & verified
   <what is finished, which tests or gates passed or failed with exact commands or errors, and what is not yet verified>

   ## Decisions & constraints
   <decisions already settled in this session with their why, plus user rules or constraints to preserve>

   ## Context & dead ends
   <key file paths and symbols, root causes or findings uncovered, and approaches tried and ruled out>

   ## Next steps
   <the exact first action to resume with, followed by the remaining steps>

   ## Open questions & risks
   <what waits for the user, blockers, unverified assumptions, or none>

   ## Repo & environment state
   <branch, clean or dirty/untracked files, each unpushed commit as `<short hash> <subject>`, plus local state such as stashes, running servers, or env quirks>
   ```

   Write only the handoff note; do not sweep the session for other vault notes here. Name anything that lives
   only on this machine — dirty files, unpushed commits, stashes, running servers — in
   `## Repo & environment state`.
3. From the project's directory, run `tightship vault handoff release --title "<what the work is, and where
   it stopped>"` with the body on stdin. When it fails, show its message and stop.
4. Run `tightship vault sync`. When it fails, follow `{{command:sync}}` from its step 2.
5. Tell the user, in one line: "Handoff released: \<the path release printed\> — \<the sync's last line\>."

## claim

1. Run `tightship vault sync`. When it fails, follow `{{command:sync}}` from its step 2; when that ends
   without a sync, stop and claim nothing, since the remote may hold a newer handoff.
2. From the project's directory, run `tightship vault handoff claim`. When it prints
   `no handoff for <scope>`, tell the user, word for word, "No handoff waits for \<scope\>; nothing changed."
   and stop.
3. Run `tightship vault sync` again, as in step 1, so the other machines see the handoff is gone.
4. Compare each handoff's `## Repo & environment state` with this checkout:
   - Check every named commit locally with `git cat-file -e <hash>^{commit}`. If any commit is missing
     locally, run `git fetch` and check again.
   - Compare the current branch (`git branch --show-current`) and working tree (`git status --porcelain`)
     against what the handoff names. On the same machine, uncommitted files that are still modified here are
     not a difference.
   - Name each real difference with its sentence, word for word:
     - "Commit \<hash\> is not in this repository; it stayed on the machine that released the handoff."
     - "The handoff was released on branch \<name\>, and this checkout is on \<name\>."
     - "The handoff names uncommitted changes to \<files\>; they stayed on the other machine."
5. Summarize where work stopped, the next step, the open questions or risks, and any repository difference,
   then wait for the user before acting on them.
