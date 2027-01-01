+++
name = "grilling"
description = "Use before planning non-trivial or ambiguous work, or on a 'grill' trigger, to ask each decision one at a time."
+++

# Grilling

Every decision that shapes the work belongs to the user. This skill finds those decisions and asks them one
at a time, so the plan that follows holds nothing the user has not chosen. A choice the user first meets in
the plan costs a rejected plan and a second round; a choice the agent made alone costs a correction after
the work.

## What is a decision

Anything that changes what gets built, its size, or its structure: a tool, a library, a service, a standard
or a format, where data lives, a limit or a retention, an architectural boundary, what a user sees, the
scope, and the stages.

The agent decides alone the wording and the names of variables and functions. The names that structure the
system are the user's, by the next section.

## Names that structure the system

A module, an entity, a table, or a route is hard to rename once other code, data, or people depend on it, so
the user confirms its name before the code is written. The same holds for a column, an API field, an event, a
permission role, a command, or an environment variable whose name leaves a doubt: its word is neither in the
glossary nor in the system, or more than one name fits. `created_at` leaves none.

- **Where a name comes from.** The words the users say and read, in the project's glossary, its requirements,
  and its screens. A thing the system already names keeps that name. When no word is found, the table says so.
- **How it is asked.** Every new name comes in the table of [the plan](#the-plan), to confirm or correct in
  one pass. A name the user contests becomes a question of its own.
- **A structural name that is already bad**, on something this work changes, goes in the plan with the
  proposed name and the number of files the rename touches. A bad one is invented, generic, too long,
  repeats its folder, or translates a technical term. If the user agrees, the rename is a stage of its
  own, before the change. Otherwise the work keeps the current name everywhere.

## What the repository already answers

A fact the repository shows or records, such as the stack, the architecture, the branches, or the languages,
is confirmed when there is a reason to doubt it, or when the work changes it or rests on it enough that a
mistake costs rework: much of the work improves code whose current state is not to be trusted, and a wrong
choice taken as settled passes without the user seeing it. Otherwise the work follows it and asks nothing.
The situation decides, and the table gives examples, not the whole list:

| Confirm it | Follow it |
| --- | --- |
| The user complains about the current state or questions it | An update of what exists, with nothing questioned |
| A refactor, a migration, or an improvement touches it | A fix or a feature only follows the existing pattern |
| The repository enters the workflow for the first time, and the user has not confirmed the fact yet | The user already answered it, in this session or in another command |
| The record and the code disagree, or the code holds two patterns | The record and the code agree |
| It was inferred, no record states it, and the work rests on it | It does not affect this work |

One reason to confirm outweighs every reason to follow. When it is still unclear, ask.

## Before the first question

- **Check the open issues** for work that already owns the change, duplicates it, or breaks with it. What
  already has an issue is folded into that issue.
- **A bugfix is investigated first**, down to a confirmed root cause, before any question about the fix. With
  a vault, the investigation starts with `tightship vault search` on the symptom: the trap may already be on
  record.
- **Look up every fact** the repository, its history, or the tools can give. The clone is compared with its
  remote first (`git fetch`, then `git status -sb`); a clone behind it answers with stale facts.
- **Search the vault**, when there is one (`tightship vault path` succeeds): `tightship vault search` with
  the subsystem and the kind of task. A note can hold a decision or a trap the repository does not; one that
  bears on the work is named in the question it shapes.
- **A sub-issue of an epic in progress:** read every doc the epic's earlier commits changed
  (`git diff --stat <integration-branch>...HEAD -- docs`). A decision taken while implementing lands in
  the domain doc, not back in the spec. Work another sub-issue owns stays with it, unless it has to land
  together for the build to stay green; what lands early is named in the plan and noted on the issue that
  owned it.
- **Count the files the work touches**, consumers of anything it deletes or moves included. A count too
  large to read in one sitting makes the stages a decision of their own.
- **Read in full the files and folders the work touches**, and weigh by the contract's "Where code goes" where
  each piece of the change belongs and whether what is there already fails it.
- **A backend module created, or one whose architecture changes:** load `{{skill:backend-architecture}}` with
  {{capability:skill-tool}} before the first question about it. A module that departs from the project's default
  shows the reason in its row of the plan's table.
- **A new screen, or frontend files that move:** load `{{skill:frontend}}` with {{capability:skill-tool}}
  before the first question about it, and take where each file goes from the structure of the project's
  framework. A new or redesigned screen has a drawn draft, made before the plan and linked in it.
- **A design system created, or its look reworked:** load `{{skill:design-system}}` with
  {{capability:skill-tool}} before the first question about it. The base of the look is confirmed first,
  and its draft is chosen before the plan.
- **Order the decisions** so that an answer able to remove others comes first.

## One question per turn

The question is written in the chat as plain text, and the turn ends on it, with no question dialog: a
dialog hides the chat above it and squeezes the options into previews too narrow to read. It carries:

- what is being decided and why it matters to this work, in words; a requirement or a decision record is
  named by what it says, never by its ID alone;
- the real options, each with what it gives and what it costs: the size of the work, what it locks in,
  and what it rules out;
- the recommendation and its reason;
- every number or term a reader might not know, explained;
- how many decisions remain after this one.

A fact to confirm is asked the same way: "Detected: \<fact\>. Confirm, or say what changes."

**Routine values** that leave the shape of the work as it is, such as lengths, lifetimes, quotas, and error
codes, come in one table instead, each with its value and its reason, to confirm or correct in one pass. A
value the user contests becomes a question of its own.

**A standard, a format, or a tool** is researched before it is asked: the options come with their sources
and, when the format is not obvious, a concrete example of each. The order of preference is the de facto
global standard, then ISO, then the ecosystem's convention, and only then one of our own.

**A frontend choice** says what role the piece plays, who makes the call, who caches it, and who links the
two, and shows the market-standard answer next to the recommendation. A choice offered by library name
alone gets answered blind.

## After each answer

- The answer is recorded and the next question follows. A correction that opens a new decision joins the
  queue.
- An answer that leaves room for two readings gets one follow-up question, never an assumption.
- An answer the agent gives is never scope: only what the user states as required becomes required.

## The plan

When no decision remains, the plan is one chat message: the decisions taken, then what changes, by file or
by area, the stages, and how each one closes. It holds no decision the user has not made and no open risk:
each risk is a settled decision or a test that locks the behavior, and anything found while writing it is
asked first, and the plan waits. The user answers "ok" or corrects it in free text, and
work starts at the ok. The decisions open the plan, or the spec when the grilling serves one, so they are
written down and none is asked twice.

**The files and the names** come in one table, and the same ok confirms them. It has a row for each file or
folder the work creates, changes, moves, or splits, one row for a group of equivalent files, and a row for each
new name of [the section above](#names-that-structure-the-system):

| File or name | Action | What it does | Where the word comes from |
| --- | --- | --- | --- |

The last cell is filled only for a new name.

**A file or folder already badly organized** that the work touches gets its split proposed as a stage of its
own, before the change, with the point of "Where code goes" that fails. If the user refuses, it stays as it is
and the new code goes to its own file beside it. One the work does not touch is left out.

## Never do

- Fill a decision in to complete a file.
- Invent an option to have something to ask; when only one option is real, say so and ask for the
  confirmation.
