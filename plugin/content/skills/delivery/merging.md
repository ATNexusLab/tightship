# Merging

Only when you ask to merge a PR/MR:

1. Check CI/pipeline status, required approvals, and conflicts via `{{skill:project-host}}`. Stop on a
   failing pipeline, missing approval, or conflict — never bypass them.
2. Merge using the repository's configured merge method, without deleting the branch automatically.
3. Verify the linked issue state and update the board card per `{{skill:project-host}}` (GitHub: `Staging`
   on integration branch, `Done` on `main`; GitLab: closing handles `Done`).
4. Ask separately before deleting the local or remote branch. Release stays with each project; this flow only
   ensures delivered issues are closed and the board reflects it.
