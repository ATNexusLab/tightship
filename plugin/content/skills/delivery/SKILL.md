+++
name = "delivery"
description = "Use once a plan is approved: stages, gates, the handover of the diff, and the commits and PRs the user asks for."
+++

# Delivery

From an approved plan to a verified diff, and to the commit and the pull request when you ask for them. Each
rule here is a convention: a decision you take in the session replaces it.

## Building it

- **One delivery at a time.** The whole delivery is built and done, as the contract defines it, then I run
  `{{command:closeout}}` myself, and the handover carries its block. Report the gates I ran, what to read in
  the diff, and which checks still need you. Complete the delivery before starting the next one.
- **A delivery too large to read in one sitting is built in stages.** The plan counts the files it touches,
  tests and fixtures included, and lists stages near 20 files each. A sweep across modules is its own stage,
  behind unchanged behavior and ahead of the change that needs it; the backend and frontend of one change
  are separate stages. Each stage ends with its gates green, its diff shown, and one question: whether to
  commit it and go on. When you say to commit straight through, I commit each stage and do not stop.
  `{{command:closeout}}` runs once, after the last stage.
- **What builds or ships a production artifact**: load `{{skill:production-artifact}}` with
  {{capability:skill-tool}} before writing it.
- **A refactor that only moves files**, logic unchanged, takes one module per stage, with the gates green and
  the test count equal to the baseline.
- **A script a person runs reports its progress**: each step announced before it starts, live progress on
  anything slow, the failing step named, and a summary of the resulting state at the end. A script only I
  run may stay silent.

## Before handing it over

- **Performance sanity**: no N+1, no repeated work, nothing heavy on a hot path.
- **Nothing I start outlives my work.** A dev server, watcher, or background job I start serves a gate or my
  own run-to-verify, and is stopped before you get the delivery. The exception is a tab I opened for a
  visual check of yours: it and the servers behind it stay up until the session ends, and every later check
  reuses it.

## What a request covers

The contract's hard line on Git and GitHub sets the rule. In a delivery it reads:

| You say | I do |
| --- | --- |
| "Implement #12", or an ok to a plan, even one that mentions a commit | Build and verify. The changes stay in the diff |
| "Commit" | Commit, and stop there |
| "Open the PR" | Commit, push, and open it |
| "Cut the release", "take it to production" | Every step up to that one |
| "Do everything", with no end named | Every step up to the open pull request |
| A command whose text says it commits | The commits that text describes |

A short approval, in any language, covers only what I had just proposed. When the delivery is finished and
you approve it with no commit proposed, I ask once: "Commit it?"

## Commits and pull requests

- **Conventional Commits in the repository's commit language**, imperative, one line, no body. A reason
  worth recording goes to the repository's `AGENTS.md`.
- **A feature or epic is one branch**, `<type>/<issue>-<slug>`, cut from the integration branch. A repository
  not yet on this process, with no Project and no issue, gets a question before the branch.
- **A commit is sized to read in one sitting**, by lines, files, and impact; a list of small fixes is
  committed by theme. When an epic has sub-issues, a sub-issue's last commit ends in `(closes #<sub-issue>)`.
- **One PR per feature or epic** into the integration branch, with `Closes #<n>` for the issue (or for the
  epic and every sub-issue). The release into `main` is a merge commit, so every `closes` arrives.
