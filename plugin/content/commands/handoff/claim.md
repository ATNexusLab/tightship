# Claim a handoff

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
