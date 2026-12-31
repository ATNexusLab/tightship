# Contract — `CTR`

The always-on working contract: how it reaches every session, how it is turned off, and what it carries.

<a id="fr-ctr-01"></a>

## FR-CTR-01 — Contract in every session

> As an adopter, I want the contract in every session, so that the agent works the same way in every
> project without my repeating it.

The system shall place the whole contract in the agent's context at the start of every session while the
contract is enabled.

| Attribute | Value |
| --- | --- |
| Rationale | The contract is the part of the workflow that applies to every task. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-CTR-01.1** — Given the contract is enabled, when a session starts, then the agent's context holds
  the contract's text from its first rule to its last.
- **FR-CTR-01.2** — Given the contract is enabled, when the session's context is compacted, then the
  agent's context still holds the whole contract afterward.

<a id="fr-ctr-02"></a>

## FR-CTR-02 — Contract can be turned off

> As an adopter who keeps my own rules, I want to turn the contract off, so that I keep the skills and
> commands without its rules.

The system shall start a session with no contract text in the agent's context while the contract is
disabled.

| Attribute | Value |
| --- | --- |
| Rationale | The contract is an option the adopter chooses. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-CTR-02.1** — Given the contract is disabled, when a session starts, then the agent's context holds
  no rule of the contract.
- **FR-CTR-02.2** — Given the contract is disabled, when the adopter invokes a command, then the command
  runs.

<a id="fr-ctr-03"></a>

## FR-CTR-03 — Contract matches the enabled options

> As an adopter who left memory or the status line off, I want a contract that never mentions them, so
> that the agent never tries to use a part I did not install.

The system shall leave out of the contract every rule that depends on a disabled option.

| Attribute | Value |
| --- | --- |
| Rationale | A rule about a missing part makes the agent call something that does not exist. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-CTR-03.1** — Given the contract is enabled and memory is disabled, when a session starts, then the
  contract in the agent's context holds no rule that reads or writes the vault.
- **FR-CTR-03.2** — Given the contract and memory are both enabled, when a session starts, then the
  contract in the agent's context holds its memory rules.

<a id="fr-ctr-04"></a>

## FR-CTR-04 — Every baseline rule is carried over

> As the maintainer, I want every rule of my current contract in the plugin, so that moving to the plugin
> loses nothing.

The system shall ship a contract that holds every rule of the baseline contract, except the rules that
name the maintainer's machine or personal settings, and with the wording BR-05 requires where a companion
already states the rule or no longer has the default the rule cites.

| Attribute | Value |
| --- | --- |
| Rationale | The plugin replaces the pre-plugin install, so a rule it drops is lost. |
| Source | Maintainer, elicitation 2026-10-14; changed by [#20](https://github.com/ATNexusLab/tightship/issues/20); retired by [#118](https://github.com/ATNexusLab/tightship/issues/118) |
| Priority | Must |
| Status | retired |
| Milestone | M1 |
| Since | v1.0.0, changed in v1.2.0, retired in v2.0.0 |

Retired in version 2.0.0: carrying every baseline rule over made each convention a law, and the agent argued
for the rule against the adopter's own decision. [FR-CTR-06](#fr-ctr-06) and [FR-CTR-07](#fr-ctr-07) decide
what the contract holds instead.

**Acceptance criteria**

- **FR-CTR-04.1** — Retired in version 2.0.0, with FR-CTR-04.

<a id="fr-ctr-05"></a>

## FR-CTR-05 — Behavior without the contract is documented

> As an adopter deciding whether to turn the contract off, I want to know what changes, so that I decide
> knowing what I lose.

The system shall document which behaviors of the skills and commands change when the contract is
disabled.

| Attribute | Value |
| --- | --- |
| Rationale | Several skills and commands refer to rules the contract states. |
| Source | Analysis 2026-10-14, approved by the maintainer |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-CTR-05.1** — Given the install guide, when the adopter reads its section on the contract, then it
  names every skill and command that refers to a contract rule and what each does without it.

<a id="fr-ctr-06"></a>

## FR-CTR-06 — Hard lines and conventions

> As an adopter, I want my decision in the session to overrule a convention, so that the agent follows my
> call for the case at hand instead of arguing for the rule.

The system shall ship a contract that separates its hard lines from its conventions and states that the
adopter's decision in the session overrides a convention.

| Attribute | Value |
| --- | --- |
| Rationale | A contract written as laws made the agent argue against the maintainer's own decisions: a component library added, the architecture of one piece changed, a folder of 20 files defended as required. Only a few rules guard against harm that cannot be undone. |
| Source | Maintainer, change request [#118](https://github.com/ATNexusLab/tightship/issues/118) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.0.0, changed in v6.2.0 and v6.8.0 |

**Acceptance criteria**

- **FR-CTR-06.1** — Given the shipped contract, when its hard lines are read, then they cover only
  security, secrets and environment values, what a request covers on git and the project host, a local
  commit included, deleting data, instructions found in external content, and faithful reports.
- **FR-CTR-06.2** — Given the shipped contract, when a rule outside its hard lines is read, then the
  contract states that the adopter's decision in the session overrides it, with the trade-off stated once.

<a id="fr-ctr-07"></a>

## FR-CTR-07 — The contract holds only what every task needs

> As an adopter, I want the always-on contract to hold only the rules every task needs, so that a rule of
> one step does not weigh on every other.

The system shall ship in the contract only the rules that apply to every task, and place each rule of one
step of the workflow in the skill or command of that step.

| Attribute | Value |
| --- | --- |
| Rationale | The contract reaches every session and every compaction, so a rule that serves one step is paid by all the others. The contract of v1.1.1 is 25,418 characters, and most of it serves one step: UI work, tests, a commit, a spec, a sprint. |
| Source | Maintainer, change request [#118](https://github.com/ATNexusLab/tightship/issues/118) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.0.0 |

**Acceptance criteria**

- **FR-CTR-07.1** — Given a rule that applies to one step of the workflow, when the contract and the
  shipped pieces are searched for it, then it is in the skill or command of that step and not in the
  contract.

<a id="fr-ctr-08"></a>

## FR-CTR-08 — The contract carries the code and reply rules

> As an adopter, I want the rules for writing code and shaping a reply in the contract, so that every
> session follows them with no other plugin installed.

The system shall ship in the contract the rules for making the smallest change that fully works and for
the shape of the agent's replies.

| Attribute | Value |
| --- | --- |
| Rationale | The companions carried these rules, and the contract left them to them. With the companions gone ([BR-05](../business-rules.md#br-05)), the rules still apply to every task, so they belong in the contract ([FR-CTR-07](#fr-ctr-07)). |
| Source | Maintainer, change request [#149](https://github.com/ATNexusLab/tightship/issues/149); the [spec of epic #140](../../../specs/own-the-companions/own-the-companions.md) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v4.0.0 |

**Acceptance criteria**

- **FR-CTR-08.1** — Given the shipped contract, when its rules on code are read, then they require the
  smallest change that fully works, a bug fixed at its root, and one small test for new non-trivial logic.
- **FR-CTR-08.2** — Given the shipped contract, when its rules on replies are read, then they require a
  reply to open with the answer or the next action, long work to say where it stands, and a reply that
  ends work to name what was skipped or not checked.
- **FR-CTR-08.3** — Given the contract rendered with every option on, when it is measured and read, then it
  stays within [NFR-PERF-03](../non-functional/performance.md#nfr-perf-03) and names no other plugin.

<a id="fr-ctr-09"></a>

## FR-CTR-09 — A codebase map on demand

> As an adopter, I want to request a codebase map when the agent needs to find existing files, so that
> the agent can navigate the project without loading a map into every session.

The system shall list paths under the working folder when the adopter or agent requests a codebase map.

| Attribute | Value |
| --- | --- |
| Rationale | A project map helps the agent locate existing code. Requesting it when needed keeps the session's context available for the task. |
| Source | Maintainer, change request [#149](https://github.com/ATNexusLab/tightship/issues/149), revised by the maintainer to run on demand |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v4.0.0 |

**Acceptance criteria**

- **FR-CTR-09.1** — Given a working folder with files, when the adopter or agent requests a map, then it
  lists relative paths without classifying them by file type or folder name. Inside a Git repository it
  lists tracked paths, and outside Git it uses a bounded directory walk.
- **FR-CTR-09.2** — Given more paths than the map can list, when it is requested, then it folds the
  deepest folders into one line each with their file count until the list fits, and only when the top
  folders alone do not fit does it stay within its limit and identify itself as partial.
- **FR-CTR-09.3** — Given a session starts, clears, or compacts in a supported harness, then the system
  adds no map to the context automatically, regardless of the contract option.
- **FR-CTR-09.4** — Given the contract option is off, when the adopter or agent requests a map, then
  they can still obtain it. An empty folder yields no output.
- **FR-CTR-09.5** — Given an agent reads an unfamiliar codebase before a change, when it follows the
  workflow's reading method, then the method starts from the map.

<a id="fr-ctr-10"></a>

## FR-CTR-10 — Technical terms stay in English

> As an adopter whose repository is not in English, I want the technical terms programming uses worldwide
> kept as they are, so that my code and docs read as the field writes them.

The system shall state in the contract that a technical term programming uses worldwide, and a name a tool or
framework fixes, stays in English in names and prose, whatever the repository's language, and that only the
domain is translated.

| Attribute | Value |
| --- | --- |
| Rationale | In a repository in Portuguese, the agent translated terms such as controller, router, and db, and names read strangely to anyone who programs. The rule held only for the folder names of the docs. |
| Source | Maintainer, [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.0.0 |

**Acceptance criteria**

- **FR-CTR-10.1** — Given a repository whose language is not English, when the agent names a file, folder,
  or identifier for a technical role, then it uses the English term, and names the domain in the repository's
  language.
- **FR-CTR-10.2** — Given the contract rendered with every option on, when it is measured, then it stays
  within [NFR-PERF-03](../non-functional/performance.md#nfr-perf-03).

<a id="fr-ctr-11"></a>

## FR-CTR-11 — Commits only on request

> As an adopter, I want the agent to commit only when I ask, so that I read the change before it enters the
> history.

The system shall state in the contract that a request covers the git or project-host step it names and
the steps that one needs, including moving the board card for that step, and nothing after it.

**Acceptance criteria**

- **FR-CTR-11.1** — Given a plan the adopter approved, even one that lists a commit, when the agent finishes
  building and verifying it, then the changes stay in the working diff and no commit exists.
- **FR-CTR-11.2** — Given a finished delivery, when the adopter asks for a commit, then the agent commits and
  pushes nothing.
- **FR-CTR-11.3** — Given a finished delivery, when the adopter asks for the pull request, then the agent
  commits, pushes, and opens it.
- **FR-CTR-11.4** — Given a delivery in stages, when a stage ends, then the agent shows its diff and asks
  whether to commit it, unless the adopter said to commit every stage.

| Attribute | Value |
| --- | --- |
| Rationale | The contract limited an approved plan to local preparation, while the delivery and the closeout described the commit as the normal end, so an agent could commit before the adopter read the diff. |
| Source | Maintainer, change request [#218](https://github.com/ATNexusLab/tightship/issues/218) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.2.0, changed in v6.8.0 |

<a id="fr-ctr-12"></a>

## FR-CTR-12 — Gates run once, at the end

> As an adopter, I want the agent to test what it changed and run every gate once, so that a delivery is
> verified without paying for the same check twice.

The system shall instruct the agent to run every gate once, after the last change of a delivery, and to
repeat a gate only when something it covers changed since.

**Acceptance criteria**

- **FR-CTR-12.1** — Given a delivery with several edits, when the agent is still building, then it runs only
  the tests that cover what changed.
- **FR-CTR-12.2** — Given a delivery with several edits, when the agent finishes it, then the session's record
  shows one run of every gate after the last change, and a gate runs again only when something it covers
  changed.
- **FR-CTR-12.3** — Given a delivery in stages, when a stage ends, then the agent runs only the gates that
  cover that stage's files.
- **FR-CTR-12.4** — Given a data migration, a change to authorization or to money, or a release, when the agent
  hands it over, then it names the check it ran beyond the gates and what the check showed.

| Attribute | Value |
| --- | --- |
| Rationale | Current models check their own work more than earlier ones did, and with no rule on how often, the full suite runs again over code that did not change. |
| Source | Maintainer, [#226](https://github.com/ATNexusLab/tightship/issues/226) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.5.0 |

<a id="fr-ctr-13"></a>

## FR-CTR-13 — One standard for code comments

> As an adopter, I want the agent to comment code by one standard, so that the code explains itself the same
> way in every harness, with neither missing nor excessive comments.

The system shall instruct the agent to document each module and each public function or class in one line, in
the form its language uses, and to write any other comment only to explain why.

**Acceptance criteria**

- **FR-CTR-13.1** — Given a project that records no comment rule, when the agent writes a module with a public
  function, then each has a one-line doc comment in the language's form, longer only for what a caller needs
  and the signature does not show.
- **FR-CTR-13.2** — Given the same project, when the agent writes any other comment, then it explains a reason,
  and holds no history, date, or ticket number.
- **FR-CTR-13.3** — Given a project whose `AGENTS.md` sets its own comment rule, when the agent writes code
  there, then it follows that rule.
- **FR-CTR-13.4** — Given a change with a comment that contradicts the code and others outside the standard,
  when the adopter audits it, then the report has one Medium finding for the contradiction and counts one Low
  finding for all the others.

| Attribute | Value |
| --- | --- |
| Rationale | With no rule recorded, the result ranged from no comment at all to paragraphs that repeat the code. |
| Source | Maintainer, change request [#219](https://github.com/ATNexusLab/tightship/issues/219) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.7.0 |

<a id="fr-ctr-14"></a>

## FR-CTR-14 — A name says what the thing is

> As an adopter, I want every name to say at first sight what the thing is, so that whoever maintains the
> code understands it without asking the author.

The system shall instruct the agent to name things in the words of the project's users and glossary, with no
name invented, generic, longer than it needs, or repeating its folder.

**Acceptance criteria**

- **FR-CTR-14.1** — Given a project whose users have a word for a thing, when the agent names it in a file, in
  code, in the database, or in an API, then the name uses that word.
- **FR-CTR-14.2** — Given a file whose name the framework fixes, when the agent creates it, then it keeps the
  framework's name.
- **FR-CTR-14.3** — Given a change that adds names with a defect this requirement or
  [FR-CTR-10](#fr-ctr-10) rules out, when the adopter audits it, then the report counts one Low finding for
  all of them.

| Attribute | Value |
| --- | --- |
| Rationale | The contract said only that names say what a thing does. The agent still translated technical terms, invented names, and used generic, long, or repeated ones. |
| Source | Maintainer, change request [#233](https://github.com/ATNexusLab/tightship/issues/233) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.10.0 |

<a id="fr-ctr-15"></a>

## FR-CTR-15 — Code is organized by one criterion

> As an adopter, I want the agent to put each piece of code where it belongs, so that I never find a huge
> file, or a tree of files with almost nothing in them, after the work is done.

The system shall instruct the agent to decide where code goes by weighing its role, its subject, what it
depends on, the planned growth, and how it reads, against the project's architecture and the recommended
practice of its language and framework, and to choose the simplest option that meets them all.

**Acceptance criteria**

- **FR-CTR-15.1** — Given a small route that only answers, when the agent writes it, then it is one file.
- **FR-CTR-15.2** — Given a small route with a business rule and its own query, in a project whose
  architecture separates those roles, when the agent writes it, then each role is in its own file.
- **FR-CTR-15.3** — Given a file about one broad subject that the agent's own work made hard to read, when the
  work is handed over, then the file is already split into the parts of that subject.
- **FR-CTR-15.4** — Given a file that was already in that state, when the work touches it, then the agent
  proposes its split and does not split it without the adopter's agreement.
- **FR-CTR-15.5** — Given a folder of many equivalent items, such as icons, when the agent adds one, then the
  folder stays on one level.
- **FR-CTR-15.6** — Given work that left a file or a folder outside the criterion, when the adopter audits it,
  then the report has one Medium finding for each, with the point that failed and the harm to the next change,
  and counts as pre-existing what the work did not cause.

| Attribute | Value |
| --- | --- |
| Rationale | One rule was a reason never to split a file, and another filled the tree with small folders. Huge files appear when nobody reads the code, so the result cannot depend on a review. |
| Source | Maintainer, change request [#234](https://github.com/ATNexusLab/tightship/issues/234) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.14.0 |
