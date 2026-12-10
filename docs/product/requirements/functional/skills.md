# Skills and commands — `SKL`

The skills the agent loads on demand and the commands the adopter invokes.

![Use cases: skills and commands](../diagrams/use-cases-skills.drawio.svg)

<a id="fr-skl-01"></a>

## FR-SKL-01 — Skills available

> As an adopter, I want the workflow's skills in my harness, so that the agent loads each one when a task
> matches it.

The system shall make each of the 13 skills of the baseline available to the agent.

| Attribute | Value |
| --- | --- |
| Rationale | The skills carry the method for each kind of task. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-SKL-01.1** — Given the plugin is installed, when the adopter lists the skills the harness offers,
  then each of the 13 baseline skills is listed.
- **FR-SKL-01.2** — Given the plugin is installed, when a skill is loaded, then the agent receives its
  whole text and every file it points to.

<a id="fr-skl-02"></a>

## FR-SKL-02 — Commands invocable

> As an adopter, I want the workflow's commands in my harness, so that I run each step of the
> development loop by name.

The system shall make each of the 9 commands of the baseline invocable by the adopter.

| Attribute | Value |
| --- | --- |
| Rationale | The commands are how the adopter drives the development loop. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-SKL-02.1** — Given the plugin is installed, when the adopter invokes any of the 9 baseline
  commands, then the agent receives that command's instructions with the adopter's arguments.
- **FR-SKL-02.2** — Given a command only the adopter starts, such as `sprint` or `bootstrap`, when a session
  starts in a harness that can hide a skill from the agent, then the agent's skill listing leaves it out,
  and the adopter still invokes it by name.

<a id="fr-skl-03"></a>

## FR-SKL-03 — References resolve

> As an adopter, I want every name a piece refers to to exist in my install, so that no instruction
> points at something missing.

The system shall resolve every reference from one shipped piece to another skill, command, subagent, or
script in the installed plugin.

| Attribute | Value |
| --- | --- |
| Rationale | A harness can rename or namespace plugin pieces, which breaks a reference written for the pre-plugin install. |
| Source | Analysis 2026-10-14, approved by the maintainer |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-SKL-03.1** — Given the built plugin, when every reference in its shipped pieces is checked, then
  each one names a piece present in that plugin under the name the harness gives it.

<a id="fr-skl-04"></a>

## FR-SKL-04 — The bootstrap writes a lean repository contract

> As an adopter, I want my repository's `AGENTS.md` to hold only what every task in it needs, so that the
> agent does not carry what the repository already shows or what serves one area.

The system shall write, through the bootstrap command, an `AGENTS.md` that holds only what applies to every
task in the repository and that its files do not show, and that describes the architecture as the current
shape, which the adopter may change.

| Attribute | Value |
| --- | --- |
| Rationale | The repository contract is read at every session, like the contract. Commands the build files state, procedures of one area, and an architecture to conform to strictly made it long, and made the agent defend the current shape against the adopter's decision to change it. |
| Source | Maintainer, change request [#118](https://github.com/ATNexusLab/tightship/issues/118) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.0.0 |

**Acceptance criteria**

- **FR-SKL-04.1** — Given a repository with no `AGENTS.md`, when the adopter runs the bootstrap command,
  then the `AGENTS.md` it writes states no command, path, or structure the repository's files state, and no
  procedure of one area or step.
- **FR-SKL-04.2** — Given a repository whose `AGENTS.md` holds such text, when the adopter runs the
  bootstrap command, then it proposes the cut and changes the file only once the adopter approves.

<a id="fr-skl-05"></a>

## FR-SKL-05 — The bootstrap writes project skills

> As an adopter, I want each procedure of one area or step of my repository as a project skill, so that the
> agent loads it only when the task needs it.

The system shall write, through the bootstrap command, each procedure of one area or step of the repository
as a skill in the repository's `.agents/skills/` folder, and make it reachable from every supported harness.

| Attribute | Value |
| --- | --- |
| Rationale | The workflow gave a repository only its `AGENTS.md`, so every procedure went there and was read at every session. `.agents/skills/` is the folder of the open Agent Skills format, the most general one the harnesses read. |
| Source | Maintainer, change request [#118](https://github.com/ATNexusLab/tightship/issues/118) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.0.0 |

**Acceptance criteria**

- **FR-SKL-05.1** — Given a repository with a procedure of one area or step, when the adopter runs the
  bootstrap command, then `.agents/skills/<name>/SKILL.md` holds that procedure.
- **FR-SKL-05.2** — Given a supported harness that does not read `.agents/skills/`, when a session starts
  in a repository with project skills, then the harness lists them.

<a id="fr-skl-06"></a>

## FR-SKL-06 — A skill edits prose for people

> As an adopter, I want a skill that removes the tells of machine writing from prose meant for people, so
> that docs, pull requests, and issues read as written by their author.

The system shall ship a skill that edits prose written for people so that it reads as written by its
author, without changing what it says.

| Attribute | Value |
| --- | --- |
| Rationale | The contract sent every text for people through a companion that did this. With the companions gone ([BR-05](../business-rules.md#br-05)), the workflow carries the skill itself. |
| Source | Maintainer, change request [#149](https://github.com/ATNexusLab/tightship/issues/149); the [spec of epic #140](../../../work/specs/own-the-companions/own-the-companions.md) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v4.0.0 |

**Acceptance criteria**

- **FR-SKL-06.1** — Given the built plugin in a supported harness, when the skill list is read, then the
  prose skill is listed with its description, and the contract's rule on prose names it.
- **FR-SKL-06.2** — Given a text the skill edited, when the result is compared with the original, then
  every claim, fact, name, number, date, and quote of the original is in it.

<a id="fr-skl-07"></a>

## FR-SKL-07 — The bootstrap sets up the editors the project uses

> As an adopter, I want the bootstrap to set up VS Code, Zed, or both, so that the project opens in my
> editor with its formatter, linter, tasks, and diagrams working and no manual step.

The system shall write, through the bootstrap command, the setup of each editor the adopter confirms,
VS Code in `.vscode/` and Zed in `.zed/`, and export every diagram so that both editors render it.

| Attribute | Value |
| --- | --- |
| Rationale | The bootstrap wrote `.vscode/` only, and the diagrams it exports turned black in Zed's preview, which resolves no `light-dark()` color and shows a transparent background on a dark editor. |
| Source | Maintainer, [#156](https://github.com/ATNexusLab/tightship/issues/156); the [spec of epic #158](../../../work/specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md) |
| Priority | Should |
| Status | approved |
| Milestone | M3 |
| Since | v4.1.0 |

**Acceptance criteria**

- **FR-SKL-07.1** — Given a repository the adopter bootstraps for Zed, when it opens in Zed, then files
  format on save, the linter the gates run shows its diagnostics, and the `docs: serve` task runs, with no
  manual setup.
- **FR-SKL-07.2** — Given a diagram the workflow exported, when the file is read, then it holds 0
  `light-dark(` colors, its background is white, and draw.io still opens the embedded diagram.

<a id="fr-skl-08"></a>

## FR-SKL-08 — A skill keeps production artifacts lean

> As an adopter, I want the agent to build production artifacts that carry only what runs, so that no
> image or bundle ships development dependencies or files the program never reads.

The system shall ship a skill, loaded when the agent writes or changes what builds or ships a production
artifact and by the audit command when its target does, that keeps the artifact to the build output, the
runtime dependencies, and the files read at run time.

| Attribute | Value |
| --- | --- |
| Rationale | In two projects the production image installed the development dependencies, and no ignore file kept the rest of the repository out. |
| Source | Maintainer, [#157](https://github.com/ATNexusLab/tightship/issues/157); the [spec of epic #158](../../../work/specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md) |
| Priority | Should |
| Status | approved |
| Milestone | M3 |
| Since | v4.1.0 |

**Acceptance criteria**

- **FR-SKL-08.1** — Given the built plugin in a supported harness, when the skill list is read, then the
  production artifact skill is listed with its description, and the delivery skill names it.
- **FR-SKL-08.2** — Given a project whose artifact carries a development dependency, has no ignore file or
  an open one, or builds and runs in one step, when the adopter runs the audit command on it, then each
  case is reported as a finding.

<a id="fr-skl-09"></a>

## FR-SKL-09 — The docs follow one structure by audience and lifecycle

> As an adopter, I want the docs the workflow writes to sit in one structure grouped by who reads them
> and how long they live, so that I find a doc without knowing the history of the folder.

The system shall prescribe, through the docs skill and the bootstrap command, one docs structure that
keeps apart the description of the product and the system, the decisions, the history of the work, and
the pages for users.

| Attribute | Value |
| --- | --- |
| Rationale | The root of `docs/` mixed the living description of the system, the history of the work, the pages for users, and the files of the site, and each doc type was placed one at a time. |
| Source | Maintainer, [#138](https://github.com/ATNexusLab/tightship/issues/138); ADR 0005 |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.2.0 |

**Acceptance criteria**

- **FR-SKL-09.1** — Given a repository the adopter bootstraps, when its docs are written, then each of the
  four groups sits in its own folder under `docs/`, and the internal docs site builds with exit code 0.
- **FR-SKL-09.2** — Given a repository whose docs follow the previous structure, when the adopter runs the
  bootstrap on it, then the bootstrap lists every folder it moves and every link it rewrites, and changes
  nothing until the adopter approves the list.

<a id="fr-skl-10"></a>

## FR-SKL-10 — The bootstrap writes project docs, client docs, or both

> As an adopter who delivers a project to a client, I want the bootstrap to write docs that present the
> project to the client, next to or instead of the docs for whoever builds it, so that the client gets
> documentation written for them.

The system shall write, through the bootstrap command, the project docs, the client docs, or both, as the
adopter confirms.

| Attribute | Value |
| --- | --- |
| Rationale | The bootstrap documented a repository only for whoever builds it, and a project delivered to a client had no piece for the docs that present it. |
| Source | Maintainer, [#138](https://github.com/ATNexusLab/tightship/issues/138); ADR 0005 |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.2.0 |

**Acceptance criteria**

- **FR-SKL-10.1** — Given an adopter who confirms the client docs, when the bootstrap ends, then the client
  docs hold an explanation, a tutorial, how-to guides, and a reference, in the client's language, with no
  link into the project docs, and their own site builds with exit code 0.
- **FR-SKL-10.2** — Given an adopter who confirms the project docs only, when the bootstrap ends, then no
  client docs exist.
- **FR-SKL-10.3** — Given a diff that changes what a page of the client docs describes, when the adopter
  runs the closeout command, then it names that page to update.

<a id="fr-skl-11"></a>

## FR-SKL-11 — The docs export to one PDF, whole or by page

> As an adopter who sends the docs to a client or a reviewer, I want a button on the docs site that exports
> the docs, or the pages I choose, to a single PDF in the site's identity, so that I stop copying the docs
> by hand.

The system shall export, from a button on the docs site, the current page, its section, the folders and
pages the reader checks, or the whole docs to a single PDF, built from the HTML the site renders.

| Attribute | Value |
| --- | --- |
| Rationale | The docs existed only as Markdown and as a local site, and sending them to someone outside the repository meant copying them by hand. |
| Source | Maintainer, [#162](https://github.com/ATNexusLab/tightship/issues/162) |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.3.0 |

**Acceptance criteria**

- **FR-SKL-11.1** — Given the docs site, when the reader exports all docs, then one PDF holds every page of
  the site's navigation, in its order, with the diagrams rendered.
- **FR-SKL-11.2** — Given a folder or pages checked in the export dialog, when the reader exports, then the
  PDF holds only those pages, in the navigation's order.
- **FR-SKL-11.3** — Given a repository with client docs, when the reader opens the client docs site, then
  it has the same export.
- **FR-SKL-11.4** — Given the site in its dark scheme, when the reader exports, then the PDF is in the light
  scheme.

<a id="fr-skl-12"></a>

## FR-SKL-12 — The closeout names the docs a diff affects

> As an adopter, I want each doc to list the code it describes and the closeout to name every doc a diff
> touches, so that I stop guessing which doc to update after a change.

The system shall read the code paths each doc lists in its front matter, under `covers`, match them
against the files a diff changes, and name every doc they match during the closeout command.

| Attribute | Value |
| --- | --- |
| Rationale | The closeout left the agent to work out which doc a diff touched, and no doc said which code it described, so the docs fell behind the code. |
| Source | Maintainer, [#160](https://github.com/ATNexusLab/tightship/issues/160) |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.4.0 |

**Acceptance criteria**

- **FR-SKL-12.1** — Given a doc whose `covers` matches a file the diff changes, when the adopter runs the
  closeout command, then it names that doc and records whether it was updated or still holds.
- **FR-SKL-12.2** — Given a diff that changes no file a doc covers, when the adopter runs the closeout
  command, then it names no doc from `covers`.
- **FR-SKL-12.3** — Given an untracked file that a doc covers, when the closeout runs, then that doc is
  named.

<a id="fr-skl-13"></a>

## FR-SKL-13 — A check reports the docs that drifted from the code

> As an adopter, I want one command that reports where the docs no longer match the repository, run at
> every sprint close, so that broken links and stale names stop piling up between releases.

The system shall report, with the file and line of each finding, the links to a file or anchor that does
not exist, the references to files, symbols, and commands that no longer exist in the code a doc covers,
the `covers` patterns that match no file, the system docs that cover no code, and the `TODO`, `FIXME`, and
`TBD` markers, and shall exit with a non-zero code when it finds any.

| Attribute | Value |
| --- | --- |
| Rationale | No step of the loop read the docs as a whole, so broken links, names the code dropped, and forgotten markers piled up between releases. |
| Source | Maintainer, [#160](https://github.com/ATNexusLab/tightship/issues/160) |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.4.0 |

**Acceptance criteria**

- **FR-SKL-13.1** — Given a doc that links to a file or an anchor that does not exist, when the check runs,
  then it reports the doc and the line and exits with code 1.
- **FR-SKL-13.2** — Given a doc whose `covers` lists code, when that code drops a file, symbol, or
  subcommand the doc names, then the check reports the reference.
- **FR-SKL-13.3** — Given a doc under `docs/system/` with no `covers`, other than a folder's `README.md`,
  when the check runs, then it reports the doc.
- **FR-SKL-13.4** — Given a doc under `docs/work/`, when the check runs, then it checks only its links.
- **FR-SKL-13.5** — Given a repository with client docs, when the check runs, then it checks them too.
- **FR-SKL-13.6** — Given the adopter closes a sprint, when the sprint command runs, then it runs the check
  and proposes each finding as an item of the next sprint.
- **FR-SKL-13.7** — Given docs with no finding, when the check runs, then it exits with code 0.

<a id="fr-skl-14"></a>

## FR-SKL-14 — The sprint is estimated and capped from its own history

> As an adopter, I want each sprint plan to estimate its items and stop at the pace the last sprints
> held, and each close to record how the estimates fared, so that every plan corrects the next one.

The system shall, during the sprint command's plan, propose an estimate in points for each item from
similar items that already closed, ask each assigned person's days available, and cap the sprint at the
average points per person-day of the last three sprints, going past the cap only on an explicit decision;
and shall, during its close, record the points planned, delivered, and carried, update that average, and
give a cause for each item whose actual size ran more than half over or under its estimate, all in
`docs/work/roadmap/estimation.md`.

| Attribute | Value |
| --- | --- |
| Rationale | The sprint plan had no estimate, capacity, or velocity, and the close recorded only what was done, so each plan was a guess and nothing from the last sprint corrected the next. |
| Source | Maintainer, [#161](https://github.com/ATNexusLab/tightship/issues/161) |
| Priority | Should |
| Status | approved |
| Milestone | M4 |
| Since | v4.5.0 |

**Acceptance criteria**

- **FR-SKL-14.1** — Given a history with closed sprints, when the adopter plans a sprint, then each item
  gets a proposed estimate of 1, 2, 3, 5, or 8 points that cites a similar closed item, and the plan states
  the cap from the days each person gives.
- **FR-SKL-14.2** — Given items whose estimates add up past the cap, when the adopter plans, then the plan
  stops and goes on only on an explicit decision, which the sprint's plan records.
- **FR-SKL-14.3** — Given fewer than three closed sprints in the history, when the adopter plans, then the
  cap uses the ones there are; given none, the plan says it has no cap.
- **FR-SKL-14.4** — Given an item whose actual size was more than half over or under its estimate, when the
  adopter closes the sprint, then `docs/work/roadmap/estimation.md` gets one line with its cause.
- **FR-SKL-14.5** — Given a Project with no `Estimate` field, when the adopter runs the bootstrap, then the
  field is created as a number.
