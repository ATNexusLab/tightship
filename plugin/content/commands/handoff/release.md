# Release a handoff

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
