# Skills and commands — `SKL`

The skills the agent loads on demand and the commands the adopter invokes.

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
| Since | v2.0.0, changed in v6.14.0 |

**Acceptance criteria**

- **FR-SKL-04.1** — Given a repository with no `AGENTS.md`, when the adopter runs the bootstrap command,
  then the `AGENTS.md` it writes states no command, path, or structure the repository's files state, and no
  procedure of one area or step, except the pattern of FR-SKL-04.3.
- **FR-SKL-04.2** — Given a repository whose `AGENTS.md` holds such text, when the adopter runs the
  bootstrap command, then it proposes the cut and changes the file only once the adopter approves.
- **FR-SKL-04.3** — Given a repository with code, when the bootstrap writes its `AGENTS.md`, then the file
  records in a few lines the pattern new code follows and names what departs from it, and never the whole tree.
- **FR-SKL-04.4** — Given code that holds two patterns, or none that suits its language and framework, when the
  bootstrap runs, then it asks which one new code follows and recommends the one of the language or framework.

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
| Source | Maintainer, change request [#149](https://github.com/ATNexusLab/tightship/issues/149); the [spec of epic #140](../../../specs/own-the-companions/own-the-companions.md) |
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
VS Code in `.vscode/` and Zed in `.zed/`, with only the extensions the project misses without them, each
one configured, and export every diagram so that both editors render it.

| Attribute | Value |
| --- | --- |
| Rationale | The bootstrap wrote `.vscode/` only, and the diagrams it exports turned black in Zed's preview, which resolves no `light-dark()` color and shows a transparent background on a dark editor. |
| Source | Maintainer, [#156](https://github.com/ATNexusLab/tightship/issues/156); the [spec of epic #158](../../../specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md) |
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
- **FR-SKL-07.3** — Given the extensions the bootstrap proposes, when the adopter reads the list, then each
  one states what is missed without it and the settings it enters with.
- **FR-SKL-07.4** — Given a project whose commands the editor already lists, when the bootstrap writes its
  tasks, then none repeats one of those commands.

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
| Source | Maintainer, [#157](https://github.com/ATNexusLab/tightship/issues/157); the [spec of epic #158](../../../specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md) |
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

## FR-SKL-09 — The docs follow one structure by reader

> As an adopter, I want the docs the workflow writes to sit in one structure grouped by who reads them, with
> folder names in my docs' language, so that each reader opens one folder and finds what is theirs.

The system shall prescribe, through the docs skill, one docs structure under `docs/`, created by the bootstrap
command, that keeps apart what can be sent outside the project, what the product must be, how the system is
built, the specs, the decisions, and the pages a user follows, named in the language of the repository's docs.

| Attribute | Value |
| --- | --- |
| Rationale | The structure of version 4.2.0 grouped the docs by type more than by reader: the roadmap the team follows sat among the developer's specs, the client docs sat outside `docs/`, and a repository in Portuguese got folders named in English. |
| Source | Maintainer, 2026-12-14; ADR 0006 |
| Priority | Should |
| Status | approved |
| Milestone | M5 |
| Since | v4.2.0, changed in v5.0.0 and v6.0.0 |

**Acceptance criteria**

- **FR-SKL-09.1** — Given a repository the adopter bootstraps, when the bootstrap ends, then each group the
  adopter confirmed has its folder under `docs/`, and the internal docs site builds with exit code 0.
- **FR-SKL-09.2** — Given a repository whose docs follow a previous structure, when the adopter runs the
  bootstrap on it, then the bootstrap lists every folder it moves, every file it renames, and how many links
  it rewrites, and changes nothing until the adopter approves the list.
- **FR-SKL-09.3** — Given a repository whose docs are in Portuguese, when its docs are written, then the
  folder names are in Portuguese, the terms the market uses in English stay in English, and the docs commands
  work as they do with the English names.
- **FR-SKL-09.4** — Given a repository with no `docs/`, when the adopter runs the requirements command before
  the bootstrap, then it asks the language of the docs and their folder names before writing, and the
  bootstrap does not ask them again.

<a id="fr-skl-10"></a>

## FR-SKL-10 — The bootstrap writes project docs, client docs, or both

Retired in version 5.0.0: the client docs were a user manual and presented neither the scope nor the
architecture. [FR-SKL-15](#fr-skl-15) replaces them, and the manual is part of it.

| Attribute | Value |
| --- | --- |
| Rationale | The bootstrap documented a repository only for whoever builds it, and a project delivered to a client had no piece for the docs that present it. |
| Source | Maintainer, [#138](https://github.com/ATNexusLab/tightship/issues/138); ADR 0005 |
| Priority | Should |
| Status | retired |
| Milestone | M4 |
| Since | v4.2.0 |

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
- **FR-SKL-11.3** — Given a repository with presentation docs, when the reader opens their site, then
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
- **FR-SKL-12.4** — Given a presentation page whose `covers` lists another doc, when a diff changes that doc,
  then the closeout names the page.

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
- **FR-SKL-13.4** — Given a spec or a sprint's page, when the check runs, then it checks only its links.
- **FR-SKL-13.5** — Given a page of the presentation docs that links into the project's other docs, or that
  lists no source under `covers`, when the check runs, then it reports the page.
- **FR-SKL-13.6** — Given the adopter closes a sprint, when the sprint command runs, then it runs the check
  and proposes each finding as an item of the next sprint.
- **FR-SKL-13.7** — Given docs with no finding, when the check runs, then it exits with code 0.
- **FR-SKL-13.8** — Given docs whose folders have names of their own, when the check runs, then it applies the
  same rules to them, and reports a name that matches no folder and a name given to a path the structure does
  not have.

<a id="fr-skl-14"></a>

## FR-SKL-14 — The sprint is estimated and capped from its own history

> As an adopter, I want each sprint plan to estimate its items and stop at the pace the last sprints
> held, and each close to record how the estimates fared, so that every plan corrects the next one.

The system shall, during the sprint command's plan, propose an estimate in points for each item from
similar items that already closed, ask each assigned person's days available, and cap the sprint at the
average points per person-day of the last three sprints, going past the cap only on an explicit decision;
and shall, during its close, record the points planned, delivered, and carried, update that average, and
give a cause for each item whose actual size ran more than half over or under its estimate, all in
`docs/product/roadmap/estimation.md`.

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
  adopter closes the sprint, then `docs/product/roadmap/estimation.md` gets one line with its cause.
- **FR-SKL-14.5** — Given a Project with no `Estimate` field, when the adopter runs the bootstrap, then the
  field is created as a number.

<a id="fr-skl-15"></a>

## FR-SKL-15 — The docs that leave the project are ready to send

> As an adopter, I want documents that present my project to whoever is outside it, kept next to the
> project's other docs, so that I send one without writing it from nothing.

The system shall write, through the docs command, docs that present the project to a reader who does not
know technology and to an engineer from outside, in the language the adopter confirms for them, each readable
without any other doc of the project.

| Attribute | Value |
| --- | --- |
| Rationale | No doc could be sent to a client, a government secretary, or another agency: each one had to be generated again and adjusted several times. |
| Source | Maintainer, 2026-12-14; [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | M5 |
| Since | v5.0.0, changed in v6.0.0 |

**Acceptance criteria**

- **FR-SKL-15.1** — Given an adopter who confirms them, when the docs command ends, then the repository has an
  overview of at most 400 words, the scope, the features, and how the system works, with no name of a
  technology and no requirement ID.
- **FR-SKL-15.2** — Given the same repository, when the technical sheet is read, then it states the
  architecture, the technologies, the integrations, the infrastructure, and how access and personal data are
  treated, in at most 2,000 words, with no known flaw, risk, or server address.
- **FR-SKL-15.3** — Given any of these docs, when its links are followed, then none leads into the project's
  other docs.

<a id="fr-skl-16"></a>

## FR-SKL-16 — The team validates the docs that are theirs

> As someone who works on the processes or the requirements of a project, I want docs I can read without
> programming, so that I confirm what the system must do before it is built.

The system shall prescribe, through the docs and requirements skills, one page per business process, a
requirement text that the team and the developer share, and a table of who can do what.

| Attribute | Value |
| --- | --- |
| Rationale | A process was only a diagram among the requirements, and the requirements opened with codes and named files, so the people who had to approve them could not. |
| Source | Maintainer, 2026-12-14 |
| Priority | Must |
| Status | approved |
| Milestone | M5 |
| Since | v5.0.0 |

**Acceptance criteria**

- **FR-SKL-16.1** — Given a project where people hand work to each other, when its docs are written, then each
  process has a page with who takes part, the diagram, how it is today, what the system changes, and the
  requirements that came from it.
- **FR-SKL-16.2** — Given a requirement the workflow writes, when it is read, then it states no field type,
  error code, or call between parts of the system, and the spec that details it cites its ID.
- **FR-SKL-16.3** — Given a project with more than one role, when its requirements are written, then one table
  states which role can do each action.

<a id="fr-skl-17"></a>

## FR-SKL-17 — A skill picks each diagram by the question it answers

> As an adopter, I want the agent to choose the notation that answers the question at hand and to follow its
> standard, so that each diagram is correct and serves who reads it.

The system shall ship one skill that maps each question to a notation, states when not to use it, carries the
rules of each notation apart from the drawing tool, and is loaded before a diagram is drawn or reviewed.

| Attribute | Value |
| --- | --- |
| Rationale | One notation was fixed per doc type and summed up in a few lines, which produced invalid diagrams and diagrams the reader could not use. |
| Source | Maintainer, [#174](https://github.com/ATNexusLab/tightship/issues/174) and 2026-12-14; ADR 0007 |
| Priority | Must |
| Status | approved |
| Milestone | M5 |
| Since | v5.0.0 |

**Acceptance criteria**

- **FR-SKL-17.1** — Given a question the skill maps, when the agent draws its answer, then it uses that
  notation and reads the rules of no other.
- **FR-SKL-17.2** — Given a question the skill does not map, when the agent has to draw it, then it proposes a
  notation and waits for the adopter.
- **FR-SKL-17.3** — Given a drawing tool the adopter chose for a type of diagram, when the agent draws that
  type, then it uses that tool.

<a id="fr-skl-18"></a>

## FR-SKL-18 — A command turns the docs into a file to send

> As an adopter, I want to say who receives the docs, about what, and in which format, so that I get a file
> cut for them from text I have already approved.

The system shall generate, through a command, a PDF, a Word document, or slides from the presentation docs,
cut for the recipient the adopter names, after the adopter approves the text.

| Attribute | Value |
| --- | --- |
| Rationale | The site exports whole pages to PDF only. A shorter cut, an editable file, or slides for a meeting were made by hand. |
| Source | Maintainer, 2026-12-14 |
| Priority | Must |
| Status | approved |
| Milestone | M5 |
| Since | v5.0.0 |

**Acceptance criteria**

- **FR-SKL-18.1** — Given a recipient, a subject, and a format, when the adopter runs the command, then the
  text is shown first and the file is generated only after the adopter approves it.
- **FR-SKL-18.2** — Given the file, when its text is compared with the presentation docs, then it states no
  fact they do not hold, unless the adopter gave it in the session.
- **FR-SKL-18.3** — Given a template of the adopter's organization, when the file is generated in that
  template's format, then it has the template's header, fonts, and colors.
- **FR-SKL-18.4** — Given a program the format needs and the machine lacks, when the adopter runs the command,
  then it names the program and how to install it, and writes nothing.

<a id="fr-skl-19"></a>

## FR-SKL-19 — The bootstrap updates one area at a time

> As an adopter, I want the bootstrap to show what is out of date in my repository and change only what I
> pick, so that updating is a short routine.

The system shall compare, through the bootstrap command, a repository already on the workflow with what the
workflow writes today, show the state of the contract, the project skills, the Project, the editor, and the
docs structure and site, and update only the areas the adopter picks.

| Attribute | Value |
| --- | --- |
| Rationale | A later run went through the whole command, asked again what was already decided, and put every change under one approval. |
| Source | Maintainer, 2026-12-14; [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | M5 |
| Since | v5.0.0, changed in v6.0.0 and v6.4.0 |

**Acceptance criteria**

- **FR-SKL-19.1** — Given a repository on the workflow, when the adopter runs the bootstrap, then it shows the
  state of each area and changes nothing until the adopter picks.
- **FR-SKL-19.2** — Given an area named in the command, when it runs, then only that area is compared,
  approved, and changed.
- **FR-SKL-19.3** — Given a decision the repository already records and no reason to doubt it, when the
  bootstrap updates an area, then it is not asked again.
- **FR-SKL-19.4** — Given a recorded or detected fact that the adopter questions, that the code contradicts,
  or that the work is about to change, when the bootstrap runs the area it belongs to, then the adopter
  confirms it before anything is written.

<a id="fr-skl-20"></a>

## FR-SKL-20 — A command describes what exists

> As an adopter, I want one command that writes the docs describing my project and realigns them when they
> fall behind, so that I know what to run when a doc is out of date.

The system shall write and realign, through the docs command, the docs that describe what exists, from the
code, the decisions, and the requirements, one group at a time: how the system is built, the docs that leave
the project, the design, and the user guides.

| Attribute | Value |
| --- | --- |
| Rationale | The bootstrap set the repository up and also wrote and realigned every doc, and keeping a doc current was spread over the closeout, the sprint review, the bootstrap, and the spec, so no one knew which command fixed a stale doc. |
| Source | Maintainer, [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.0.0 |

**Acceptance criteria**

- **FR-SKL-20.1** — Given a repository with a docs structure and no description of the system, when the
  adopter runs the docs command, then it writes the docs of each reader the adopter confirms and changes
  nothing until the adopter approves the list.
- **FR-SKL-20.2** — Given a doc that no longer matches the code it covers, when the adopter runs the docs
  command, then it lists that doc with what changed and realigns it once the adopter approves.
- **FR-SKL-20.3** — Given a group named in the command, when it runs, then only that group is compared and
  changed.
- **FR-SKL-20.4** — Given the docs command, when it runs, then it asks the adopter nothing about what the
  product must do, and writes nothing in the requirements, the processes, the roadmap, the specs, or the
  decisions.
- **FR-SKL-20.5** — Given a doc the closeout or the sprint review finds out of date, when either reports it,
  then the report names the docs command.
- **FR-SKL-20.6** — Given a delivery whose closeout finds a doc out of date, when the agent runs the docs
  command, then it asks for approval before writing and leaves the change uncommitted next to the code; run by
  the adopter, the command commits each group.

<a id="fr-skl-21"></a>

## FR-SKL-21 — Each command names the next step

> As an adopter, I want each command to end by naming what comes next in my situation, so that I follow the
> workflow without remembering its order.

The system shall end each command of the development loop with the next step for the repository's
situation, and keep the order of the commands by situation in one table the agent can load at any time.

| Attribute | Value |
| --- | --- |
| Rationale | The workflow showed one fixed line from requirements to release, while the starting point and the steps change with the situation: a new project, a repository adopting the workflow, a feature, a fix, a change of requirement. No command said what came after it. |
| Source | Maintainer, [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.0.0, changed in v6.12.0 |

**Acceptance criteria**

- **FR-SKL-21.1** — Given a command of the development loop, when it ends, then its last line names the next
  command for the repository's situation.
- **FR-SKL-21.2** — Given a session outside any command, when the adopter asks what comes next, then the
  agent answers from the table of situations.
- **FR-SKL-21.3** — Given the next step, when the command ends, then it does not start that step; the
  adopter starts it, in the same session or another.

<a id="fr-skl-22"></a>

## FR-SKL-22 — Each command checks what it needs first

> As an adopter, I want a command to tell me what is missing before it starts, so that I do not run it in
> the wrong order and redo work.

The system shall check, at the start of each command of the development loop, that what the command reads
exists, and when something is missing, name it and the command that creates it before doing anything else.

| Attribute | Value |
| --- | --- |
| Rationale | Only the sprint checked what it needed. A command run out of order wrote docs without requirements or planned without a Project. |
| Source | Maintainer, [#213](https://github.com/ATNexusLab/tightship/issues/213) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.0.0 |

**Acceptance criteria**

- **FR-SKL-22.1** — Given a repository missing something a command reads, when the adopter runs that
  command, then it names what is missing and the command that creates it, and asks whether to go on before
  writing anything.

<a id="fr-skl-23"></a>

## FR-SKL-23 — A skill holds the finish of interface work

> As an adopter who is not a frontend specialist, I want the agent to apply the finish a reviewer expects
> and to check the rendered screen, so that I stop correcting the same interface mistakes.

The system shall ship a frontend skill that holds the rules every stack shares, the traps of each UI
library, framework, and styling layer the project uses, read on demand, and a verification of each screen
the work changed at five widths in a browser.

| Attribute | Value |
| --- | --- |
| Rationale | The maintainer corrected the same mistakes almost daily (off-centre controls, misaligned grids, screens waiting on the server, layouts broken on phones), and the rules lived only in the maintainer's notes. |
| Source | Maintainer, [#198](https://github.com/ATNexusLab/tightship/issues/198) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.1.0 |

**Acceptance criteria**

- **FR-SKL-23.1** — Given the built plugin, when the frontend skill is loaded, then it names one file for
  each of React, Vue, Svelte, Angular, plain HTML, Next.js, React Router, TanStack Router, Nuxt, SvelteKit,
  Astro, Tailwind CSS, Sass, and CSS, and each file resolves.
- **FR-SKL-23.2** — Given a screen the work changed, when the agent reports it done, then the report names
  the widths and states checked in a browser, or says the screen was not checked and why.

<a id="fr-skl-24"></a>

## FR-SKL-24 — A skill defines a brand

> As an adopter, I want the agent to build my product's brand from facts I know, so that I choose among
> finished directions instead of inventing a positioning from nothing.

The system shall ship a brand skill that asks the adopter only for facts about the product, its customers,
and their alternatives, researches the category, and proposes two or three complete brand directions to
choose from.

| Attribute | Value |
| --- | --- |
| Rationale | Most people cannot state a positioning, so a brand built by questions stalls, and one generated without them takes choices away from the adopter and looks generic. |
| Source | Maintainer, [#198](https://github.com/ATNexusLab/tightship/issues/198) |
| Priority | Should |
| Status | approved |
| Milestone | — |
| Since | v6.1.0 |

**Acceptance criteria**

- **FR-SKL-24.1** — Given a project with no brand, when the adopter asks for one, then the agent asks one
  fact per turn, reports its research with sources, and offers two or three directions, each with a
  positioning statement, voice, palette, type, and a page showing it applied.

<a id="fr-skl-25"></a>

## FR-SKL-25 — A skill turns the brand into a design system

> As an adopter, I want the agent to turn my brand into tokens and components kept in one place, so that
> every screen takes its colors, sizes, and motion from the same source.

The system shall ship a design system skill that has the adopter choose where the tokens live, from CSS
custom properties, a DTCG file built by Style Dictionary, or the docs page, and defines the token layers,
scales, and component set.

| Attribute | Value |
| --- | --- |
| Rationale | Without one source, screens pick their own values, the docs and the code drift, and the result looks like every generated interface. |
| Source | Maintainer, [#198](https://github.com/ATNexusLab/tightship/issues/198) |
| Priority | Should |
| Status | approved |
| Milestone | — |
| Since | v6.1.0 |

**Acceptance criteria**

- **FR-SKL-25.1** — Given a project with no recorded token source, when the agent creates its design
  system, then it asks the adopter to choose among the three sources with the cost of each and records the
  answer in the repository's `AGENTS.md`.

<a id="fr-skl-26"></a>

## FR-SKL-26 — A skill makes a web app installable and offline

> As an adopter, I want the agent to build the progressive web app level my product needs, so that it
> installs, works offline, or sends notifications without the traps of each platform.

The system shall ship a progressive web app skill with one file for each level, installable, offline
reading, offline writing, and push, read for the level the adopter chooses and every level it needs.

| Attribute | Value |
| --- | --- |
| Rationale | Service worker caches that never update, missing iPhone install guidance, and offline writes applied twice are mistakes agents repeat. |
| Source | Maintainer, [#198](https://github.com/ATNexusLab/tightship/issues/198) |
| Priority | Could |
| Status | approved |
| Milestone | — |
| Since | v6.1.0 |

**Acceptance criteria**

- **FR-SKL-26.1** — Given a project with no recorded level, when the agent starts progressive web app
  work, then it asks the adopter the level with the cost of each, records it in the repository's
  `AGENTS.md`, and reads only the files of that level and the levels it needs.

<a id="fr-skl-27"></a>

## FR-SKL-27 — A skill handles the project host natively

> As an adopter working on GitHub or GitLab, I want the workflow to use each host's native resources
> without my repeating CLI commands or moving board cards by hand, so that planning, delivery, reviews,
> and merges work cleanly on every plan.

The system shall ship one skill, loaded on demand from one file per scenario, that handles project-host
operations natively for GitHub, GitLab Free, and GitLab Premium — boards, epics, sprints, estimates,
dependencies, pull or merge requests, review publishing, received review comments, and merging — while
commands and other skills stay host-neutral.

| Attribute | Value |
| --- | --- |
| Rationale | Commands and skills named GitHub and `gh` directly, never moved board cards during delivery, and left GitLab, merging, and received review comments uncovered. |
| Source | Maintainer, [#220](https://github.com/ATNexusLab/tightship/issues/220) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.8.0 |

**Acceptance criteria**

- **FR-SKL-27.1** — Given a repository with no `Project host` line in its `AGENTS.md`, when `bootstrap`
  runs, then it detects the host and plan, confirms them with the adopter, and records the line; outside
  `bootstrap`, the agent detects on the spot and suggests recording it, and whenever a feature fails
  because of the plan, it stops and states that the recorded line is outdated.
- **FR-SKL-27.2** — Given a recorded scenario (GitHub, GitLab Free, or GitLab Premium), when an epic,
  sprint, delivery, or review step runs, then the agent uses that scenario's native resources and loads
  only the files that scenario needs.
- **FR-SKL-27.3** — Given a requested delivery or sprint step that changes an issue's stage, when the
  agent carries it out, then it moves the board card as part of the step without an extra question and
  fixes cards left behind by merges made on the site.
- **FR-SKL-27.4** — Given a review of another person's pull or merge request, when the adopter asks to
  publish it, then the agent shows the briefing and the exact text for approval first, and submits a
  formal approval or change request only when the adopter asks for it explicitly.
- **FR-SKL-27.5** — Given comments on the adopter's own pull or merge request or a request to merge it,
  when `delivery` handles them, then it triages comments and gets approval before replying or resolving
  threads, and before merging it checks the pipeline, approvals, and conflicts, uses the repository's
  configured merge method, and stops on a failing pipeline or missing approval.

<a id="fr-skl-28"></a>

## FR-SKL-28 — The board follows the execution order

> As an adopter, I want the board to list the work in the order it will be done, so that the next card is
> the next thing to do.

The system shall keep an epic's written execution order, the order of its child items, their dependency
links, and the board cards in agreement, placing each card when it creates an issue, adds one to an epic, or
changes a dependency.

| Attribute | Value |
| --- | --- |
| Rationale | Only the epic command placed cards, once, at the top of the column, with the epic away from its child items, and no step read the board back. |
| Source | Maintainer, change request [#235](https://github.com/ATNexusLab/tightship/issues/235) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.9.0 |

**Acceptance criteria**

- **FR-SKL-28.1** — Given a board with queued work, when the adopter publishes an epic, then its cards enter
  `Todo` below that work, in execution order, with the epic right above its child items where the host shows
  both as cards.
- **FR-SKL-28.2** — Given a published epic, when a child item is added in the middle of its sequence, then
  its card, the dependency links of its neighbors, the order of the child items, and the epic's written order
  all place it there.
- **FR-SKL-28.3** — Given an issue with no epic and no dependency, when the agent creates it, then its card
  goes to the end of `Backlog`, unless the adopter says where it goes.
- **FR-SKL-28.4** — Given a write to the board, the start of a delivery, or a sprint's plan or close, when
  the agent reads the board, then it moves a card that sits above unfinished work it depends on, reports the
  move, and shows any other difference for the adopter to decide.
- **FR-SKL-28.5** — Given an epic whose first child item starts, when the agent moves that item, then the
  epic moves to `In Progress` with it, and reaches a later stage only when every child item has.
- **FR-SKL-28.6** — Given a board view with an automatic sort, when the agent checks the order, then it
  reports that the sort hides the manual order and leaves the view as it is.

<a id="fr-skl-29"></a>

## FR-SKL-29 — The adopter confirms the names that structure the system

> As an adopter, I want to confirm the names the system is built on before the code uses them, so that I do
> not find a bad one when it is expensive to change.

The system shall have the adopter confirm each new name of a module, entity, table, or route, and each other
new name that data or people outside the code depend on and that leaves a doubt.

| Attribute | Value |
| --- | --- |
| Rationale | The agent decided every name alone, so a wrong module or table name was found only after code and data depended on it. |
| Source | Maintainer, change request [#233](https://github.com/ATNexusLab/tightship/issues/233) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.10.0, changed in v6.14.0 |

**Acceptance criteria**

- **FR-SKL-29.1** — Given planned work that adds a module, an entity, a table, or a route, when no decision
  remains, then the plan shows the new names in the table of its files, each with its meaning and where the word
  comes from.
- **FR-SKL-29.2** — Given a new column, API field, event, permission role, command, or environment variable,
  when its word is neither in the glossary nor in the system, or more than one name fits, then it is in that
  table, and otherwise it is not.
- **FR-SKL-29.3** — Given a structural name that appears while the agent builds, when the name stays inside
  the diff, then the work goes on with a provisional name that the handover lists to confirm.
- **FR-SKL-29.4** — Given the same case, when the name would leave the diff before the handover, then the agent
  asks before using it.
- **FR-SKL-29.5** — Given a repository with a glossary, when the adopter confirms a new domain term, then the
  term and its meaning enter the glossary in the same diff. A repository with no glossary gets none.
- **FR-SKL-29.6** — Given work that changes something whose structural name has a defect, when the agent
  presents the plan, then the plan shows the current name, the proposed one, and how many files the rename
  touches, and nothing is renamed without the adopter's agreement.

<a id="fr-skl-30"></a>

## FR-SKL-30 — A run loads only the part it works on

> As an adopter, I want each command and skill to load only what the work at hand uses, so that a session
> spends its context and its cost on my work.

The system shall keep the text of a command or a skill that serves a single case apart from the rest, and
have the agent read it only when that case applies.

| Attribute | Value |
| --- | --- |
| Rationale | A bootstrap of one area loaded the text of all five, about three times what the run used. |
| Source | Maintainer, [#242](https://github.com/ATNexusLab/tightship/issues/242) and [#234](https://github.com/ATNexusLab/tightship/issues/234) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.11.0 |

**Acceptance criteria**

- **FR-SKL-30.1** — Given a harness that reads a command's parts apart, when the adopter runs the bootstrap on
  one area, then the agent loads that area's text and the common part, and no other area's.
- **FR-SKL-30.2** — Given a harness that reads a command as one file, when the plugin is built, then that file
  holds every part.
- **FR-SKL-30.3** — Given the bootstrap with no area, when it runs, then it goes through the five areas in the
  same order and with the same approvals as before.
- **FR-SKL-30.4** — Given a command whose steps split by case, such as planning or closing a sprint, when the
  adopter runs one case in a harness that reads a command's parts apart, then the agent loads the steps of the
  others only when that case calls for them.
- **FR-SKL-30.5** — Given a skill with a part that serves one case, such as merging or measuring a database,
  when the agent works on a task outside that case, then it does not load that part, and when the task is in
  that case, it loads the part before the step that needs it.

<a id="fr-skl-31"></a>

## FR-SKL-31 — The plan shows where the code goes

> As an adopter, I want the plan to list the files it creates, changes, or splits, so that I can correct where
> the code goes before it is written.

The system shall show, inside the plan, each file and folder the work creates, changes, moves, or splits, with
what it does, together with the new names to confirm.

| Attribute | Value |
| --- | --- |
| Rationale | The adopter found where the code went only in the diff, when moving it costs a second round. |
| Source | Maintainer, change request [#234](https://github.com/ATNexusLab/tightship/issues/234) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.14.0 |

**Acceptance criteria**

- **FR-SKL-31.1** — Given planned work, when the agent presents the plan, then one table lists each file or
  name with the action, what it does, and where the word of a new name comes from.
- **FR-SKL-31.2** — Given planned work that touches a file or folder already badly organized, when the agent
  presents the plan, then it proposes the split as a stage of its own, before the change.
- **FR-SKL-31.3** — Given that split refused, when the agent builds, then the old file is not split and the new
  code goes to its own file beside it.
- **FR-SKL-31.4** — Given such a file found during the work, or in work with no plan, when the work is handed
  over, then the handover reports it with a proposed split.
- **FR-SKL-31.5** — Given an edit judged at a glance, when the agent makes it, then it shows no table.

<a id="fr-skl-32"></a>

## FR-SKL-32 — Each part of a backend gets the architecture it needs

> As an adopter, I want the agent to weigh which architecture my backend and each of its modules need, so that
> a simple part stays simple and a part full of rules is protected.

The system shall recommend the layered or the hexagonal architecture for a backend by weighing the signs of the
case, take the one most of the system calls for as the project's default, and let a module depart from it.

| Attribute | Value |
| --- | --- |
| Rationale | The skill imposed one tree, born in one language, on every stack, and turned a simple application away with no architecture. |
| Source | Maintainer, change request [#236](https://github.com/ATNexusLab/tightship/issues/236) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.15.0 |

**Acceptance criteria**

- **FR-SKL-32.1** — Given a backend whose modules only create, read, update, and delete records, when the agent
  plans it, then it recommends the layered architecture, and no file only passes a call along.
- **FR-SKL-32.2** — Given a project with a recorded default, when a new module calls for the other architecture,
  then the plan's table of files shows the departure and its reason, and the adopter's ok confirms it.
- **FR-SKL-32.3** — Given a backend with no recorded default, when the bootstrap runs or the first backend work
  is planned, then the agent asks for the default once, with its recommendation and the signs behind it.
- **FR-SKL-32.4** — Given a default or a departure the adopter confirmed, when the work is handed over, then
  the `AGENTS.md` records it.
- **FR-SKL-32.5** — Given a change inside an existing module, when the agent makes it, then the module keeps
  its architecture. If the module no longer fits it, the plan proposes the switch as a stage of its own.
- **FR-SKL-32.6** — Given a framework with a structure of its own, when the agent organizes the backend, then
  it keeps the framework's folders and file names.
- **FR-SKL-32.7** — Given a module that needs another, in either architecture, when the agent writes the call,
  then it uses only what the other module exposes. Reading the other's tables follows
  [FR-SKL-38](#fr-skl-38).

<a id="fr-skl-33"></a>

## FR-SKL-33 — Background work, sign-in, and observability start from a recommendation

> As an adopter, I want the agent to recommend where to start with background work, sign-in, and observability,
> so that my project takes on a new service only when the case calls for it.

The system shall recommend a starting point for background work, for sign-in, and for observability, with the
signs that call for something else, and leave the choice to the adopter.

| Attribute | Value |
| --- | --- |
| Rationale | No piece said where to start, so the agent chose a message service or a sign-in mechanism with no criterion the adopter could see. |
| Source | Maintainer, change request [#236](https://github.com/ATNexusLab/tightship/issues/236) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.15.0 |

**Acceptance criteria**

- **FR-SKL-33.1** — Given a project with a database and no message service, when it needs background work, then
  the agent recommends a queue in that database, or names the signs that call for a message service.
- **FR-SKL-33.2** — Given a system people use in a browser, when the agent plans its sign-in, then it recommends
  a session for the browser and tokens for the other clients.
- **FR-SKL-33.3** — Given a project with no sign-in, when the agent plans one, then it recommends the
  framework's own accounts, or names the signs that call for an external provider.
- **FR-SKL-33.4** — Given a new backend, when the agent writes its first request, then the log is structured and
  each entry carries the identifier of the request, and metrics and traces are recommended only with a sign that
  calls for them.
- **FR-SKL-33.5** — Given a recommendation of this requirement, when the adopter chooses otherwise, then the
  agent follows the choice.

<a id="fr-skl-34"></a>

## FR-SKL-34 — A backend takes the recommended structure of its ecosystem

> As an adopter, I want the agent to know how my language and framework organize a backend, so that new code
> goes where a developer of that ecosystem looks for it.

The system shall hold the recommended structure of nine backend ecosystems, for the layered and the hexagonal
architecture, and organize a backend by the one of its ecosystem.

| Attribute | Value |
| --- | --- |
| Rationale | With the single tree gone, the agent would guess how each ecosystem organizes an application. |
| Source | Maintainer, change request [#237](https://github.com/ATNexusLab/tightship/issues/237) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.16.0 |

**Acceptance criteria**

- **FR-SKL-34.1** — Given a backend with no pattern of its own, in one of the nine ecosystems, when the agent
  plans a module, then its folders and file names are the ones that ecosystem recommends for the module's
  architecture.
- **FR-SKL-34.2** — Given an adopter who rejects the structure a backend has, when the agent plans its
  reorganization, then the plan starts from the structure the ecosystem recommends.
- **FR-SKL-34.3** — Given a backend in one of the nine ecosystems, when the agent plans or writes a module,
  then it reads the structure of that ecosystem and of no other.
- **FR-SKL-34.4** — Given a backend in any other ecosystem, when the agent plans a module, then it follows the
  official docs of that ecosystem and names the page it used.
- **FR-SKL-34.5** — Given a structure the system holds, when the adopter reads it, then it links its sources
  and says what the official docs leave open.

<a id="fr-skl-35"></a>

## FR-SKL-35 — Each API style has its own rules

> As an adopter, I want the agent to weigh which style my API needs and to follow the standards of that style,
> so that whoever calls it finds what the style promises.

The system shall hold the rules of REST, SOAP, GraphQL, RPC, and events apart from the rules every API shares,
and recommend the style of a new API by weighing the signs of the case.

| Attribute | Value |
| --- | --- |
| Rationale | Every style but HTTP shared four lines, SOAP had none, and no standard was named for errors, so the agent chose the style and its formats with no criterion the adopter could see. |
| Source | Maintainer, change request [#238](https://github.com/ATNexusLab/tightship/issues/238) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.17.0 |

**Acceptance criteria**

- **FR-SKL-35.1** — Given a new API with no style chosen, when the agent plans it, then it recommends a style,
  starting from REST, and names the signs behind it.
- **FR-SKL-35.2** — Given a search that crosses several tables, such as the catalog of a store, when the agent
  recommends the style, then it weighs GraphQL for that part, and the other parts may keep another style.
- **FR-SKL-35.3** — Given an API that already follows a style or a format of its own, or an adopter who chooses
  another, when the agent works on it, then it keeps that one.
- **FR-SKL-35.4** — Given a task on one style, when the agent plans or writes it, then it reads the common rules
  and the rules of that style, and of no other.
- **FR-SKL-35.5** — Given a new REST API, when it returns an error, then the error follows RFC 9457, its `type`
  alone identifies the problem, and a validation error lists each field that failed.
- **FR-SKL-35.6** — Given a GraphQL mutation that can fail for a reason the user can cause, when the agent
  designs it, then that failure is part of the result in the schema, and the top-level errors keep the rest.
- **FR-SKL-35.7** — Given a SOAP service the project calls, changes, or has to offer, when the agent works on
  it, then the WSDL is the contract and errors are the Faults of the standard.
- **FR-SKL-35.8** — Given a new webhook or event, when the agent designs it, then the receiver can recognize a
  repeated message, and can check who sent a webhook.
- **FR-SKL-35.9** — Given an RPC technology the system holds no rules for, when the agent plans with it, then
  it follows the official docs of that technology and names the page it used.

<a id="fr-skl-36"></a>

## FR-SKL-36 — A frontend takes the recommended structure of its framework

> As an adopter, I want the agent to know where files go in my frontend framework, so that a new screen lands
> where a developer of that framework looks for it.

The system shall hold where routes, components, state, and data access go in React, Next.js, React Router,
TanStack Router, Angular, Svelte, SvelteKit, Astro, Vue, and Nuxt, and organize a frontend by the one the
project uses.

| Attribute | Value |
| --- | --- |
| Rationale | The frontend skill held the traps of each framework and not its structure, so the agent guessed where a new file goes. |
| Source | Maintainer, change request [#239](https://github.com/ATNexusLab/tightship/issues/239) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.18.0 |

**Acceptance criteria**

- **FR-SKL-36.1** — Given a frontend with no pattern of its own, in a framework that lets a route's folder hold
  other files, when the agent plans a piece only one route uses, then the piece goes beside that route.
- **FR-SKL-36.2** — Given such a frontend, when several routes of one subject use a piece, then it goes in the
  folder of that subject, and a piece with no subject goes with the shared components.
- **FR-SKL-36.3** — Given an Angular or a Nuxt project, when the agent plans where a file goes, then it follows
  the structure the official docs of that framework set.
- **FR-SKL-36.4** — Given a frontend that already has a pattern of its own, when the agent adds a screen, then
  its files follow that pattern.
- **FR-SKL-36.5** — Given a project that uses a framework on top of a UI library, when the agent plans where a
  file goes, then it follows the structure of the framework and not the one of the library alone.
- **FR-SKL-36.6** — Given a frontend framework or router the system holds no file for, when the agent plans a
  screen, then it follows the official docs and names the page it used.
- **FR-SKL-36.7** — Given a structure the system holds, when the adopter reads it, then it links its sources and
  says what the official docs leave open.

<a id="fr-skl-37"></a>

## FR-SKL-37 — The look is chosen before the code and critiqued on the screen

> As an adopter, I want to choose among drawn arrangements before the code and have the agent critique the
> finished screen, so that my product is well put together and does not look like every other generated one.

The system shall start the look of a new or reworked design system from the people who use the product
and from what the project and its family already use, draw two or three arrangements of each new or
redesigned screen for the adopter to choose from, compare them with what it would make for any similar
product, and critique the built screen against the one chosen.

| Attribute | Value |
| --- | --- |
| Rationale | The design system skill listed generic looks to avoid and gave no method, and a new screen in a project with a design system was never planned, so the agent built its first idea. In the first trial, a single draft per screen came with invented colors and a structure the maintainer could only refuse. In the next ones, the screens fell back on the admin template, and then copied the personality of a product with another audience. |
| Source | Maintainer, change request [#240](https://github.com/ATNexusLab/tightship/issues/240) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.19.0 |

**Acceptance criteria**

- **FR-SKL-37.1** — Given a design system being created or its look reworked, when the agent starts, then
  it names who uses the product and the colors, the type, and the references it found, with the place of
  each, and asks which to follow when they disagree or when it found none.
- **FR-SKL-37.2** — Given a look the adopter already chose in the brand, when the agent drafts the design
  system, then the draft asks for approval only of what the brand left open.
- **FR-SKL-37.3** — Given a new or redesigned screen, when the agent plans it, then the adopter gets one HTML
  draft with two or three arrangements that differ in structure and hold at phone width with real content,
  shown at phone and desktop width, and no code of the screen is written before the choice.
- **FR-SKL-37.4** — Given a draft, when the adopter opens it, then it shows one arrangement at its real
  size with the product's header, navigation, and brand, and says which screen it is, who uses it, and
  for what.
- **FR-SKL-37.5** — Given a draft about to be shown, when the agent presents it, then it says what each
  arrangement gives and costs, and which parts it replaced for being generic.
- **FR-SKL-37.6** — Given a draft with several arrangements, when the adopter answers without naming one, then
  the agent asks which one before writing code.
- **FR-SKL-37.7** — Given a small change to a screen that exists, such as a field, a text, or a fix, when the
  agent works on it, then it makes no plan of the look and no draft.
- **FR-SKL-37.8** — Given a built screen with a chosen arrangement, when the agent critiques its screenshots,
  then it fixes every difference from it, or asks the adopter about one it cannot fix, and reports what is
  left of its other remarks after one round.
- **FR-SKL-37.9** — Given a session with no browser and no Playwright, when the agent critiques a screen, then
  it does so from the code, and the report says that the screen was not seen.
- **FR-SKL-37.10** — Given a brief or a brand that asks for one of the looks the system lists as generic, when
  the agent plans, then it follows the brief.
- **FR-SKL-37.11** — Given a new look being planned, when the agent uses a product as a reference, then it
  opens real screens of it and names what the look takes from them, or says that it could not open them.
- **FR-SKL-37.12** — Given a screen being redesigned, when the agent presents the draft, then it has opened
  the current screen, or says why it could not, and lists what each arrangement moves or drops from it.

<a id="fr-skl-38"></a>

## FR-SKL-38 — The data model and its growth are weighed case by case

> As an adopter, I want the agent to weigh how my data is shaped, and what to do when it outgrows its indexes,
> so that the database keeps protecting it and stays fast without copies I did not need.

The system shall recommend, by the signs of the case and with the cost of the choice, which module owns each
table, when a fact is stored twice, how a hierarchy, a history, and a relation to several kinds of entity are
stored, and what to do when an index is not enough.

| Attribute | Value |
| --- | --- |
| Rationale | The database skill covered keys, types, constraints, and indexes, and left these cases to the agent's guess. The backend skill forbade any access to another module's data, while its own files for three frameworks accepted reading through a relation. |
| Source | Maintainer, change request [#241](https://github.com/ATNexusLab/tightship/issues/241) |
| Priority | Must |
| Status | approved |
| Milestone | — |
| Since | v6.20.0 |

**Acceptance criteria**

- **FR-SKL-38.1** — Given two modules in one database, when one of them needs to show, filter, or sort by the
  other's data, then the agent reads it with a join or a relation, and every write goes through the module
  that owns the table.
- **FR-SKL-38.2** — Given two modules in one database, when a read decides a business rule, then the agent asks
  the module that owns the data.
- **FR-SKL-38.3** — Given a foreign key between tables of two modules, when the agent writes it, then deleting
  the parent never deletes the other module's rows.
- **FR-SKL-38.4** — Given a new model, when the agent designs it, then each fact is stored once, and a value
  fixed at the moment of an event, such as the price charged, is stored with that event.
- **FR-SKL-38.5** — Given a read that was measured as slow, when the agent proposes a copy of the data, then the
  plan says what updates the copy, how late it may be, and how it is rebuilt.
- **FR-SKL-38.6** — Given a hierarchy of variable depth, when the agent models it, then each row refers to its
  parent, and a write that would create a cycle is refused.
- **FR-SKL-38.7** — Given data about money, permissions, or the state of a process, when the agent models it,
  then it asks which questions about the past the system has to answer, and adds no history without one.
- **FR-SKL-38.8** — Given a relation that may point to several kinds of entity, when the agent plans it, then
  the plan shows the recommended form, the signs behind it, and its cost, and the adopter confirms it.
- **FR-SKL-38.9** — Given a query that stays slow with its index in use, when the agent proposes the next step,
  then it names the cause it measured, and recommends precomputed results, a read replica, archiving, or
  partitioning by that cause.
- **FR-SKL-38.10** — Given the texts on these subjects, when the adopter reads them, then they name no database
  engine.
