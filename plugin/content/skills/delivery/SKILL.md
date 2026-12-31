+++
name = "delivery"
description = "Use once a plan is approved: stages, gates, the handover of the diff, and the commits and PRs the user asks for."
+++

# Delivery

From an approved plan to a verified diff, and to the commit, pull or merge request, review responses, and
merge when you ask for them. Each rule here is a convention: a decision you take in the session replaces it.

Load `{{skill:project-host}}` with {{capability:skill-tool}} before any board, issue, PR/MR, review-comment,
or merge operation.

## Building it

- **Board card at start.** When a delivery implements an issue on a configured board, check for stale cards
  from earlier merges on the site, fix them, and move the current issue's card to `In Progress` as part of
  the step (no extra question), with its epic's when it is the first child item to start. Check the execution
  order in the same reading, and say before starting when the issue waits for an unfinished one. All of it per
  `{{skill:project-host}}`.

- **One delivery at a time.** The whole delivery is built and done, as the contract defines it, then I run
  `{{command:closeout}}` myself, and the handover carries its block. Report the gates I ran, what to read in
  the diff, the names still to confirm, and which checks still need you. Complete the delivery before starting
  the next one.
- **A delivery too large to read in one sitting is built in stages.** The plan counts the files it touches,
  tests and fixtures included, and lists stages near 20 files each. A sweep across modules is its own stage,
  behind unchanged behavior and ahead of the change that needs it; the backend and frontend of one change
  are separate stages. Each stage ends with the gates that cover its files green, its diff shown, and one
  question: whether to commit it and go on. When you say to commit straight through, I commit each stage and
  do not stop. After the last stage, every gate runs once, then `{{command:closeout}}`.
- **A structural name nobody confirmed**, a new module, entity, table, or route that the plan did not foresee,
  or another name `{{skill:grilling}}` would ask about, gets a provisional name and the work goes on. The
  handover lists each one in the table of that skill, and a name you change is renamed everywhere, with the
  gates that cover it run again. I stop and ask first when the name would leave the diff before the handover,
  such as a migration applied to a database whose data stays, or an API another system already calls.
- **A new domain term you confirmed enters the glossary** in the same diff, when the repository has one, with
  the meaning you confirmed, by the versioning rules of `{{skill:requirements-engineering}}`, loaded with
  {{capability:skill-tool}}. Technical names and terms already there stay out, and a repository with no
  glossary does not get one for this.
- **What builds or ships a production artifact**: load `{{skill:production-artifact}}` with
  {{capability:skill-tool}} before writing it.
- **A refactor that only moves files**, logic unchanged, takes one module per stage. Each stage also lists
  the tests and compares their count with the baseline: a test lost in a move fails no gate.
- **A script a person runs reports its progress**: each step announced before it starts, live progress on
  anything slow, the failing step named, and a summary of the resulting state at the end. A script only I
  run may stay silent.

## Risky changes

These four get a check beyond the gates, and the handover says which one ran and what it showed:

| Change | Check |
| --- | --- |
| Data migration | Run it on a copy or a throwaway database that holds data, compare the data after, and run the rollback when there is one |
| Authorization | Try the access as someone who must not have it, and see the denial |
| Money | Compare the amount with a case worked out by hand, rounding included, and repeat the operation to see that it does not charge twice |
| Release | Install the built artifact and run it |

## Before handing it over

- **Performance sanity**: no N+1, no repeated work, nothing heavy on a hot path.
- **Nothing I start outlives my work.** A dev server, watcher, or background job I start serves a gate or my
  own run-to-verify, and is stopped before you get the delivery. The exception is a tab I opened for a
  visual check of yours: it and the servers behind it stay up until the session ends, and every later check
  reuses it.

## What a request covers

The contract's hard line on Git and host actions sets the rule. Moving the board card is part of the step
requested, with no extra question. In a delivery it reads:

| You say | I do |
| --- | --- |
| "Implement #12", or an ok to a plan, even one that mentions a commit | Move the card to `In Progress`, build, and verify. The changes stay in the diff |
| "Commit" | Commit, and stop there |
| "Open the PR" / "Open the MR" | Commit, push, open it, and update the card per `{{skill:project-host}}` |
| "Address review comments" | Fetch open threads, triage in chat, apply approved fixes, and reply/resolve only with approved text |
| "Merge the PR" / "Merge the MR" | Check pipeline, approvals, and conflicts; merge with the repo's configured method; verify issue and card |
| "Cut the release", "take it to production" | Every step up to that one |
| "Do everything", with no end named | Every step up to the open pull or merge request |
| A command whose text says it commits | The commits that text describes |

A short approval, in any language, covers only what I had just proposed. When the delivery is finished and
you approve it with no commit proposed, I ask once: "Commit it?"

## Commits and pull or merge requests

- **Conventional Commits in the repository's commit language**, imperative, one line, no body. A reason
  worth recording goes to the repository's `AGENTS.md`.
- **A feature or epic is one branch**, `<type>/<issue>-<slug>`, cut from the integration branch. A repository
  not yet on this process, with no board and no issue, gets a question before the branch.
- **A commit is sized to read in one sitting**, by lines, files, and impact; a list of small fixes is
  committed by theme. When an epic has child items, a child's last commit ends in `(closes #<child>)`.
- **One PR/MR per feature or epic** into the integration branch, with `Closes #<n>` for the issue (or for the
  epic and every child item). The release into `main` is a merge commit, so every `closes` arrives.

## Review comments on your own PR/MR

When asked to review or address comments received on your own PR/MR:

1. Fetch open review threads and top-level comments via `{{skill:project-host}}`.
2. Present a critical triage in chat: for each comment, state whether it is a real bug/improvement to fix, a
   misunderstanding to clarify, or a trade-off to push back on.
3. Apply only the fixes you approve, run the gates that cover them, and show the diff.
4. Draft replies (in the repository's review language) and show the exact text; post replies and resolve
   threads via `{{skill:project-host}}` only after you approve them.

## Merging

Only when you ask to merge a PR/MR:

1. Check CI/pipeline status, required approvals, and conflicts via `{{skill:project-host}}`. Stop on a
   failing pipeline, missing approval, or conflict — never bypass them.
2. Merge using the repository's configured merge method, without deleting the branch automatically.
3. Verify the linked issue state and update the board card per `{{skill:project-host}}` (GitHub: `Staging`
   on integration branch, `Done` on `main`; GitLab: closing handles `Done`).
4. Ask separately before deleting the local or remote branch. Release stays with each project; this flow only
   ensures delivered issues are closed and the board reflects it.
