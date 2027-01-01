+++
name = "pr-review"
description = "Review someone else's PR or MR — a walkthrough of the change, verified findings, and conflicts with other open requests"
argument-hint = "[PR/MR number or URL] [--only sec|perf|arch|maint]"
invocation = "user"
+++

Review the pull or merge request: {{capability:arguments}}

Load `{{skill:project-host}}` with {{capability:skill-tool}} for all host commands.

This command **explains the change before judging it** and **never publishes automatically**. The output is
first a briefing in the chat, in the chat's language, for me to read. Publishing a review or comment on the
host happens **only when I ask**, after you show the exact text and I approve it; a formal `approve` or
`request-changes` is submitted **only when I say so explicitly**. Merging or editing the PR/MR is forbidden
here, and so is `git push` except for the fixes I approve in section 6.

## 1. Prepare

1. Fetch metadata via `{{skill:project-host}}`: number, title, body, author, base and head branches, draft
   flag, commits, files, linked issues, mergeable/conflict state, CI/pipeline status, and URL.
2. **Before reading any diff**, look for signs of an experiment: a draft, no commit in more than 14 days,
   no linked issue, an automated author, or a new isolated folder. Any of them → ask in one line whether
   the PR/MR is for real, and end the turn.
3. Fetch the PR/MR ref without touching the working tree (by `{{skill:project-host}}`) into a remote tracking
   ref `PR`. Read its files with `git show $PR:<path>`: my working tree is never touched, so pending changes
   in it do not matter.
4. `BASE=origin/<base-branch>` — the base **the PR/MR declares**, never an assumed `main`.
   `MERGE_BASE=$(git merge-base $BASE $PR)`. The review diff is **`git diff $MERGE_BASE $PR`** and nothing
   else: what the base moved afterwards is not this change's.

## 2. Understand

Read the description, the linked issues (via `{{skill:project-host}}`), and the commit messages. A deduction
from the diff is never presented as the author's stated intent.

## 3. Conflicts and overlap

1. **Merge state:** mergeable/conflict state from step 1.
2. **Base drift:** `git log --oneline $MERGE_BASE..$BASE -- <the PR/MR's files>`.
3. **Other open PRs/MRs:** list open requests and their changed files via `{{skill:project-host}}`. For each
   one sharing a file, compare line ranges first (matching `+++` and `@@` in its diff). Read its hunks only
   where the ranges cross this request's, and say in one line what it does there, whether it contradicts this
   one, and which should land first. Ranges apart → one line: `#M touches <file>, other lines`.
4. **Changed symbols:** list the functions and types this request changes or removes, and search each in the
   diffs of the other open requests. A hit is a conflict across files: one request changes the contract, the
   other calls it.
5. **Already solved elsewhere:** a linked issue closed by another PR/MR, or a commit in the drift that
   attacks the same goal.

## 4. Findings

Load `{{skill:code-audit}}` with {{capability:skill-tool}} and run its steps 2 to 5 on the review diff,
which is the work under audit; `--only <axis>` restricts the axes. Two more checks, each only when it
applies:

- the finding's file is in the base drift → `git log -L<start>,<end>:<file> $MERGE_BASE..$BASE`; if the
  base already fixed it, it leaves as *fixed in `<sha>`*;
- an open PR's hunks cross the finding's lines → it leaves as *handled in #M* when that PR fixes it.

## 5. Report

In the chat's language, one screen:

1. **Header**, one line: title · author · CI (each failing check by name, or `CI green`) · any experiment
   signal.
2. **Why and how**, up to 5 lines: the problem the PR solves and how. What the author did not state is
   marked `[inferred]`.
3. **Walkthrough**, up to 8 areas, the smaller ones grouped as `others`: one or two lines each, what it did
   before and what it does now, in the order to read them. An area where components now talk to each
   other differently ends in `(flow)`.
4. **Coverage, findings, and counts**, as `{{skill:code-audit}}` reports them.
5. **Conflicts**, from step 3, or `no conflicts`.
6. **Verdict**, one line: approve · request changes · talk first. A Critical or High finding left in the
   PR makes it request changes.

On demand, beyond what `{{skill:code-audit}}` serves:

- `diagram [area]`: load `{{skill:diagrams}}` with {{capability:skill-tool}} and draw the UML sequence
  of that flow, after the change, with the drawing tool the project uses. Render it to PNG in the review's
  working folder and give its absolute path.

## 6. Where each finding goes

- **In the PR:** `fix` → a change on top of the PR's branch, in the repository directory. Apply every finding
  marked `fix` together, run the gates, show the diff, and ask one question that names both the commit and
  the push to the PR's branch. Never force-push or rewrite the description.
- **In the review text:** `comment` → added to one text ready to paste, in the language the repository uses
  for reviews. A finding I give no destination goes there. When I ask to publish it on the host, show the
  exact text first and publish via `{{skill:project-host}}` only after I approve it (comment-only unless I
  explicitly ask for a formal approve or request-changes).
- **Pre-existing:** an issue, only after I approve the list, as `{{skill:code-audit}}` files it.

## 7. End

If my working tree is clean, check out the PR/MR branch via `{{skill:project-host}}` and say in one line that
I am on it. If it is not, give the checkout command in one line instead; a `fix` waits until the tree is
clean.
