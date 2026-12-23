+++
name = "pr-review"
description = "Review someone else's PR — a walkthrough of the change, verified findings, and conflicts with other PRs"
argument-hint = "[PR number or URL] [--only sec|perf|arch|maint]"
invocation = "user"
+++

Review the PR: {{capability:arguments}}

This command **explains the PR before judging it** and **never publishes anything on GitHub**. The output
is a briefing in the chat, in the chat's language, for me to read and then act on myself.
`gh pr review`, `gh pr comment`, `gh pr merge`, and `gh pr edit` are forbidden here, even if the output seems
to call for them. So is `git push`, except for the fixes I approve in section 6.

## 1. Prepare

1. `gh pr view <n> --json number,title,body,author,baseRefName,headRefName,isDraft,commits,files,closingIssuesReferences,mergeable,mergeStateStatus,statusCheckRollup,url`.
2. **Before reading any diff**, look for signs of an experiment: a draft, no commit in more than 14 days,
   no linked issue, an automated author, or a new isolated folder. Any of them → ask in one line whether
   the PR is for real, and end the turn.
3. `git fetch origin --prune` and `git fetch origin +pull/<n>/head:refs/remotes/origin/pr/<n>`.
   `PR=origin/pr/<n>`. Read the PR's files with `git show $PR:<path>`: my working tree is never touched,
   so pending changes in it do not matter.
4. `BASE=origin/<baseRefName>` — the base **the PR declares**, never an assumed `main`.
   `MERGE_BASE=$(git merge-base $BASE $PR)`. The review diff is **`git diff $MERGE_BASE $PR`** and nothing
   else: what the base moved afterwards is not the PR's.

## 2. Understand

Read the description, the linked issues (`gh issue view --json title,body,state,closedByPullRequestsReferences`)
and the commit messages. A deduction from the diff is never presented as the author's stated intent.

## 3. Conflicts and overlap

1. **Merge state:** `mergeable` and `mergeStateStatus`.
2. **Base drift:** `git log --oneline $MERGE_BASE..$BASE -- <the PR's files>`.
3. **Open PRs:** `gh pr list --state open --json number,title,files`. For each one sharing a file, compare
   line ranges first: `gh pr diff <m> | grep -E '^(\+\+\+|@@)'`. Read its hunks only where the ranges
   cross this PR's, and say in one line what it does there, whether it contradicts this PR, and which
   should land first. Ranges apart → one line: `#M touches <file>, other lines`.
4. **Changed symbols:** list the functions and types this PR changes or removes, and search each in the
   diffs of the other open PRs (`gh pr diff <m> | grep -n '<symbol>'`). A hit is a conflict across files:
   one PR changes the contract, the other calls it.
5. **Already solved elsewhere:** a linked issue closed by another PR, or a commit in the drift that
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
  for reviews. A finding I give no destination goes there.
- **Pre-existing:** an issue, only after I approve the list, as `{{skill:code-audit}}` files it.

## 7. End

If my working tree is clean, `gh pr checkout <n>` and say in one line that I am on the PR's branch. If it
is not, give the checkout command in one line instead; a `fix` waits until the tree is clean.
