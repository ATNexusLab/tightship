# Write docs for every reader and bootstrap by area

> **Status:** published
> **Profile:** API
> **Module:** `content/commands/`, `content/skills/`, `tightship/src/docs/`, `docs/`
> **Epic:** [#202](https://github.com/ATNexusLab/tightship/issues/202)
> **Requirements:** FR-SKL-07, FR-SKL-09, FR-SKL-11, FR-SKL-12, FR-SKL-13, FR-SKL-14;
> new: FR-SKL-15 to FR-SKL-19; retired: FR-SKL-10
> **Sprint:** none

The docs the workflow writes serve whoever programs the project. A process team cannot validate them, and
nothing in them can be sent to a client, a government secretary, or another agency without being rewritten.
This epic gives each reader documents of their own, one skill that picks the diagram by the question it
answers, a command that turns the docs into a file to send, and a bootstrap that updates one area at a time.

Terms, as used here:

- **Lay reader**: a client, a manager, or a secretary, who knows neither the project nor its technology.
- **Team**: the people of processes, requirements, and product, who know the subject and do not program.
- **Outside engineer**: a tech lead or another organization's IT, who knows the technology and not the
  project.
- **Developer**: whoever programs the project.
- **Presentation docs**: the docs that leave the project, for the lay reader and the outside engineer.
- **Area**: one part of what the bootstrap sets up: `contract`, `skills`, `project`, `editor`, or `docs`.
- **Adopter**: a person who installs the plugin ([glossary](../../../product/requirements/glossary.md)).

## Decisions this spec rests on

Confirmed by the maintainer on 2026-12-14:

1. **Four readers**: the lay reader, the team, the outside engineer, and the developer.
2. **The docs stay in one `docs/`**. `client-docs/` becomes `docs/presentation/`, `docs/work/` is dissolved,
   and everything under `presentation/` can be sent as it is
   ([ADR 0006](../../../decisions/0006-docs-are-laid-out-by-reader.md)).
3. **Folder names follow the language of the repository's docs**, with the terms the market uses in English
   left in English. The skill carries the Portuguese names ready.
4. **A requirement has one text**, read by the team and the developer. Technical detail goes to the spec.
5. **The diagram is picked by the question it answers**, from one box of notations
   ([ADR 0007](../../../decisions/0007-a-diagram-is-picked-by-the-question-it-answers.md)), in one skill with
   a file per notation. This absorbs [#174](https://github.com/ATNexusLab/tightship/issues/174).
6. **The developer's docs have a core**; everything else is written when the case calls for it.
7. **draw.io is the primary drawing tool and Mermaid the secondary**, chosen per diagram type at the
   bootstrap. A notation's rules name no tool.
8. **Every doc changes in the pull request that changes what it describes**, the presentation docs
   included.
9. **A command sends the docs**: PDF, Word, or slides, cut for one recipient from text already approved.
10. **The evolution mode diagnoses first** and changes only the areas the adopter picks.
11. **An editor extension is recommended only when its absence is felt**, and always configured.
12. **One epic, one release**, so a repository migrates once.

## Acceptance Criteria

### Contract

| Piece | Change | Read by |
| --- | --- | --- |
| `content/skills/diagrams/` | New skill: `SKILL.md` picks the notation; one file per notation and per drawing tool | The agent drawing or reviewing a diagram |
| `content/skills/project-docs/` | New structure, names table, previous layouts, documents per reader; `presentation.md` replaces `client-docs.md`; the Diagrams section moves to `diagrams` | The agent writing docs |
| `content/skills/requirements-engineering/SKILL.md` | One text per requirement, area summary, `permissions.md`; quality, version, and changelog rules from the drafted skills | The agent writing requirements |
| `content/skills/spec-writing/` | New paths; the technical detail a requirement no longer holds; the ADR rules from the drafted skill | The agent writing a spec or an ADR |
| `content/skills/api-design/SKILL.md` | An HTTP API is documented in OpenAPI, and messages and events in AsyncAPI | The agent designing an API |
| `content/commands/share.md` | New command | The adopter |
| `content/commands/bootstrap.md` | Diagnosis, areas, and the rules for the editor and the docs | The adopter |
| `content/commands/closeout.md` | Names the presentation docs a diff affects; `permissions.md` replaces the use case diagram | The adopter |
| `content/commands/{requirements,sprint,epic,spec}.md` | New paths | The adopter |
| `tightship docs check`, `tightship docs affected` | Read the folder names from `docs/README.md`; new findings | The agent and CI |

### Request

#### `docs/README.md` front matter

`folders` maps a path of the workflow's structure to the repository's own name for it, both relative to
`docs/`. It lists every path whose name differs, and is left out when none does.

```yaml
---
folders:
  presentation: apresentacao
  product: produto
  product/requirements: produto/requisitos
  system: sistema
---
```

| Field | Type | Required | Source | Rule |
| --- | --- | --- | --- | --- |
| `folders` | map of path to path | No | Written by the bootstrap | Absent → the English names |
| Key | path | Yes | [The structure](#the-structure-and-its-names) | With no `docs/` in front and no `/` at the end |
| Value | path | Yes | The adopter's confirmation | Names a folder or file that exists under `docs/` |

A path with no entry takes the name of its closest mapped folder: with `product: produto`,
`product/roadmap/sprints` is `produto/roadmap/sprints`.

The binary looks up five paths: `presentation`, `presentation/manual`, `system`, `specs`, and
`product/roadmap/sprints`, and checks every entry. The agent reads
all of them: the bootstrap writes in the root `AGENTS.md`, under Language, that the docs' folder names are in
`docs/README.md`.

#### `/tightship:bootstrap [area]`

| Argument | Type | Required | Rule |
| --- | --- | --- | --- |
| `area` | `contract`, `skills`, `project`, `editor`, or `docs` | No | Any other text is a note about the project, as today |

#### `/tightship:share [recipient, subject, format]`

| Input | Type | Required | Source | Rule |
| --- | --- | --- | --- | --- |
| Recipient | free text | Yes | The argument, or a question | Decides the cut and the tone |
| Subject | free text | Yes | The argument, or a question | Decides the pages |
| Format | `pdf`, `docx`, or `pptx` | Yes | The argument, or a question | The adopter may say Word or slides |
| Template | file in `docs/assets/templates/` | No | The repository | `.docx` for Word, `.pptx` for slides, `.typ` for PDF; more than one → a question |

### Response

#### The structure and its names

| Path | Portuguese name | Holds | Reader |
| --- | --- | --- | --- |
| `presentation/` | `apresentacao/` | What can be sent | Lay reader, outside engineer |
| `presentation/README.md` | the same | Overview | Lay reader |
| `presentation/scope.md` | `escopo.md` | What is in, what is out and why, the phase of each part | Lay reader |
| `presentation/features.md` | `funcionalidades.md` | What each kind of user can do, with the screens | Lay reader |
| `presentation/how-it-works.md` | `como-funciona.md` | The parts, the systems it talks to, how data is protected | Lay reader |
| `presentation/technical-sheet.md` | `ficha-tecnica.md` | Architecture, technologies, integrations, infrastructure, security, personal data | Outside engineer |
| `presentation/manual/` | `manual/` | `getting-started.md` (`primeiros-passos.md`), one page per task, `environments.md` (`ambientes.md`) | Whoever uses the system |
| `product/` | `produto/` | What the product must be | Team |
| `product/processes/` | `processos/` | One page per business process | Team |
| `product/requirements/` | `requisitos/` | The SRS: `functional/` (`funcional/`), `non-functional/` (`nao-funcional/`), `overview.md` (`visao-geral.md`), `business-rules.md` (`regras-de-negocio.md`), `glossary.md` (`glossario.md`), `permissions.md` (`permissoes.md`), `open-questions.md` (`questoes-abertas.md`), `CHANGELOG.md` | Team and developer |
| `product/design/` | `design/` | `brand/` (`marca/`), `pages/` (`telas/`), `tokens.md` | Team and developer |
| `product/roadmap/` | `roadmap/` | Milestones and epics, `sprints/`, `estimation.md` (`estimativas.md`) | Team |
| `system/architecture/` | `sistema/arquitetura/` | `building-blocks/` (`blocos/`), `runtime/` (`cenarios/`), `concepts/` (`conceitos/`), `deployment.md` (`implantacao.md`), `risks.md` (`riscos.md`) | Developer |
| `system/data-model/` | `sistema/modelo-de-dados/` | `access-patterns.md` (`padroes-de-acesso.md`), `storage.md` (`armazenamento.md`) | Developer |
| `specs/` | `specs/` | One folder per epic | Developer |
| `decisions/` | `decisoes/` | ADRs | Developer |
| `guides/` | `guias/` | Pages whoever installs, operates, or releases follows | By page |
| `assets/` | `assets/` | The site's files, and `templates/` | — |
| any `diagrams/` | `diagramas/` | The diagrams of the folder it sits in | — |

A name a tool or a standard fixes (`README.md`, `CHANGELOG.md`) is never translated. For a language other
than English and Portuguese, the bootstrap proposes the names and the adopter confirms them. Names carry no
accent; the site's menu shows the accents, through `nav` in `zensical.toml`.

#### The notations

| The question | Answered by | Not for |
| --- | --- | --- |
| How does the work pass from one person to another? | BPMN 2.0.2 | Databases, queues, protocols, names of technology |
| What is the rule, when it depends on several conditions? | Decision table, from DMN | A rule with one condition, which is a sentence |
| Who can do what? | Table of role × action | The order in which things happen |
| Which screens does a person go through in a task? | User flow, with the screens | What happens inside the system |
| How does a service work at the counter, on the site, and behind them? | Service blueprint | A process with no one served |
| Which parts exist, and whom do they talk to? | C4: context, container, component, deployment | The order of the calls |
| In which order do the parts talk? | UML sequence | Work people do |
| Which situations does one thing go through? | UML state machine | The steps of a process |
| Which objects does the domain have? | UML class, the domain only | The whole code, which the editor generates on demand |
| Which concepts does the business have, before the tables? | Chen | Columns and types |
| Which tables exist? | Crow's foot | A project with no database |

Chosen by the maintainer on 2026-12-14, where a notation has no single standard: Chen as the textbooks teach it,
with attributes, `1`, `M`, and `N`, and a double line for total participation; the user flow as a wireflow,
with a named rectangle for a screen not designed yet; the service blueprint by Bitner, Ostrom, and Morgan
(2008); and C4 in blue for what is ours and gray for what is not, every other notation in monochrome.

The files of the skill: `bpmn.md`, `decision-table.md`, `user-flow.md`, `service-blueprint.md`, `c4.md`,
`uml.md`, `chen.md`, `crows-foot.md`, `drawio.md`, and `mermaid.md`. The table of role × action needs no file.

#### The documents per reader

| Reader | Always | When the case calls for it |
| --- | --- | --- |
| Lay reader | Overview, scope, features, how it works | The manual, once someone outside the team uses the system |
| Outside engineer | Technical sheet | The list of APIs in it, when the project offers one |
| Team | Requirements with their rules, glossary, and permissions; roadmap | Processes, when people hand work to each other; design, when there is an interface; decision table, user flow, and blueprint, when their question exists |
| Developer | C4 context and container, a page per building block, deployment, specs, ADRs; the tables, when there is a database | C4 component for a block complex inside; sequence for a flow across blocks; states for a lifecycle with rules; classes for an object-oriented domain; Chen when the entities are discussed before the tables |

#### What `/tightship:bootstrap` shows in evolution

One row per area, with the state `up to date`, `outdated`, or `missing`:

```text
| Area | State | What changes |
| --- | --- | --- |
| docs | outdated | client-docs/ moves to docs/presentation/; docs/work/ is dissolved |
| editor | up to date | — |
```

#### What `/tightship:share` writes

`exports/<date>-<recipient>-<subject>.<format>`, with `<date>` as `YYYY-MM-DD` and the other two in lowercase
words joined by `-`. `exports/` is in `.gitignore`.

### Roles and privileges

| Role | Permission | Note |
| --- | --- | --- |
| Adopter | N/A | The pieces run in the adopter's session with the harness's permissions |

---

## Business Rules

### 1. Who runs what

The adopter starts `/tightship:bootstrap` and `/tightship:share`; neither is started by the agent. The agent
loads `diagrams` before it draws or reviews a diagram, and `project-docs` before it writes a doc.

### 2. The presentation docs stand alone

- **When:** a page under `presentation/` is written or changed.
- **What:** it links nothing outside `presentation/` but web addresses. Images are copies, kept in its own
  `assets/`. It holds no requirement ID, ADR, sprint, code path, server address, known flaw, risk, or
  technical debt.
- **Language:** the one the adopter confirmed for whoever receives it, in plain language by ISO 24495-1:
  direct order, short sentences, each acronym explained where it first appears. The pages for the lay reader
  name no technology; the technical sheet does.
- **Diagrams:** C4 context in `how-it-works.md`; context and container in `technical-sheet.md`.
- **Length:** a page is 400 words. The overview has at most 400 words, the scope and how it works 800 each,
  and the technical sheet 2,000.
- **What is not built yet** appears only with its phase.
- **Site:** `zensical.client.toml` serves `docs/presentation/` and builds into `client-site/`, as it served
  `client-docs/`.

### 3. The presentation docs follow their source

Each page under `presentation/`, the overview included and only `manual/README.md` left out, lists in
`covers` the requirements, the architecture pages, or the code it was written from. `/tightship:closeout`
names each page the diff affects, and it is updated in the same pull request.

### 4. One text per requirement

- An area's file opens with a summary in plain words: what the system does there, for whom, and what it does
  not do.
- A requirement reads in this order: name, story, what the system does, acceptance criteria, attributes.
- It uses the glossary's words. Fields, errors, and the calls between parts go to the spec, which cites its
  ID. When the product is itself a developer tool, its commands and files are its users' vocabulary and stay.
- An existing requirement is rewritten when it next changes, never in bulk.
- `permissions.md` holds the table of role × action and replaces the use case diagrams.

### 5. A process page

In this order: what it is for, when it starts and ends; who takes part and what each one does; the BPMN
diagram; how it is today and what the system changes; rules, deadlines, and exceptions, each linking the
business rule that owns it; the requirements that came from it. A project where no one hands work to anyone
has no `processes/`, and `product/README.md` says so in one line.

### 6. Picking a diagram

1. Text or a table comes first; a diagram is drawn when the order or the links do not read well in them.
2. One diagram answers one question.
3. The agent opens the file of the notation and the file of the drawing tool, and no other.
4. Notations combine: a BPMN task with a complex rule points to its decision table.
5. When nothing in the box answers, the agent proposes another notation and the adopter decides.
6. A notation's file separates what the standard demands from the workflow's convention, and links the
   source. A source read only in part is said to be so.
7. A notation's file holds its whole set of symbols, with what each one says. The agent uses the one that says
   what the source says, and adds no fact the source does not hold.
8. The drawing tool's file holds the composition: measures, text levels, line routes, and where labels go.
   C4 is in blue and gray, and every other notation in black and white with light gray headers.
9. Every diagram is opened as an image and goes through the skill's visual check before it is handed over.

### 7. The drawing tool

The bootstrap asks, word for word: "Diagrams: draw.io\<exceptions\>. Confirm, or say what changes.", where
`\<exceptions\>` is empty or `, with \<types\> in Mermaid`. Mermaid is offered for sequence, state, class, and
crow's foot. The answer goes to the root `AGENTS.md`, under Conventions, and a diagram's type always uses its
tool. Another tool the adopter names is used, and its file in the skill is not required.

### 8. The structure in `docs check`

- **Folder names:** read from `folders`; a value that names nothing under `docs/` is a finding, and so is a
  key that is not a path of [the structure](#the-structure-and-its-names).
- **System:** a page under `system/` with no `covers` is a finding, as today.
- **Presentation:** a page with no `covers`, under Rule 3, and a link that leaves `presentation/` are findings.
- **History:** `specs/` and `product/roadmap/sprints/` get only the link check, as `docs/work/` did.
- `client-docs/` and `docs/work/` are no longer recognized.

### 9. Sending the docs

1. Inputs not given are asked, one at a time.
2. It picks the pages of `presentation/` that answer the request, cuts them to the recipient, and adds no
   fact the pages do not hold.
3. A fact the request needs and the pages lack is named, with the page that should hold it. The adopter
   decides between completing the page first and sending without it.
4. The text is shown in the chat. Nothing is generated before the adopter approves it.
5. `tightship docs export` generates the file locally with no Pandoc or Typst CLI required: PDF through
   embedded Typst (with per-page PNG previews), Word (`.docx`), or slides of title, topics, and image
   (`.pptx`), with the repository's template when there is one. Any embedded `.drawio.svg` diagram is
   rasterized to PNG via draw.io CLI across all three formats; if draw.io is missing when a `.drawio.svg` is
   embedded, the command stops before writing anything.
6. Before writing to `exports/`, the command checks that `exports/` is ignored by git and asks before
   changing `.gitignore` when it is not.
7. The agent opens the result and checks every page before handing it over (via the PNG previews for PDF,
   and via LibreOffice or Microsoft Office plus `pdftoppm` when installed for Word and slides, falling back
   to a structural check and an explicit visual-inspection notice when no local Office renderer is present).
   The pages of `presentation/` are not changed, and the command never sends the file to anyone.

### 10. The bootstrap diagnoses first

- **Which path:** a repository with a project skill `gates`, or docs in the workflow's structure, current or
  previous, is on the workflow and takes **evolution**. One with code and neither takes **detection**, and an
  `AGENTS.md` it already has is read as a source. An empty one takes **decision**. The command says which
  path it took and why, and the adopter may correct it.
- **Evolution:** the command compares each area with what the workflow writes today, shows the table in
  [Response](#what-tightshipbootstrap-shows-in-evolution), and asks which areas to update. Nothing is written
  before the answer.
- **Questions:** only what is new, or what the repository contradicts. What `AGENTS.md` and the files already
  settle is not asked again.
- **Each area** has its own change list, its own approval, its own validation, and its own commit. A file or
  folder to be deleted is named apart in the list.
- **With an area as the argument,** only that area is compared and updated. A repository not yet on the
  workflow takes its whole path instead, and the command says so.

### 11. Migrating the docs

| From before ADR 0005 | From ADR 0005 | To |
| --- | --- | --- |
| `docs/requirements/`, `docs/design/` | `docs/product/requirements/`, `docs/product/design/` | the same as ADR 0005 |
| `docs/architecture/`, `docs/data-model/` | `docs/system/architecture/`, `docs/system/data-model/` | the same as ADR 0005 |
| `docs/roadmap/` | `docs/work/roadmap/` | `docs/product/roadmap/` |
| `docs/specs/` | `docs/work/specs/` | `docs/specs/` |
| — | `client-docs/` | `docs/presentation/`, its `tutorial.md`, `guides/`, and `reference/environments.md` in `manual/`, its `reference/features.md` as `features.md` |
| `process-<name>` diagrams | `docs/product/requirements/diagrams/` | `docs/product/processes/` |
| `use-cases-<area>` diagrams | `docs/product/requirements/diagrams/` | `permissions.md`; the diagram is listed for deletion |

Names follow the language of the docs in the same move. The change list holds every folder moved, every file
renamed, and the number of links rewritten. After the move, `tightship docs check` exits 0.

### 12. The docs the project gets

The bootstrap proposes, from [the documents per reader](#the-documents-per-reader), each document the project
gets and the reason for each one outside the core, and asks, word for word: "Docs for: \<readers\> — writes
\<documents\>. Confirm, or say what changes." With presentation docs in the list it also asks, word for word:
"Presentation docs in \<language\>. Confirm, or say what changes."

### 13. The editor

- **Extensions:** one enters when something in this project stops working or goes unnoticed without it, or
  when it corrects or guides while the code is written. Looks, and "may be useful", do not count, and neither
  does what the editor does by itself.
- **Configuration:** each enters with its settings. When its defaults serve, the list says which default and
  why. One that conflicts with a chosen extension goes to `unwantedRecommendations`.
- **The list** is shown before it is written, a row per extension: what is missed without it, and its
  configuration. The adopter cuts what they want.
- **Tasks:** the task that opens the docs, always; running, testing, and checking, only where the editor does
  not list the project's commands by itself, as it lists the scripts of a `package.json`.
- **Debugging:** `launch.json` only when F5 does not work without it.
- **Monorepo:** a `.code-workspace` with each app as a root, only when a language does not load the app from
  the repository's root.
- **Generated folders** stay out of the search and the file watcher.
- **Zed** gets the equivalent of each item it supports.
- **Check:** every setting written exists in the extension's own manifest, formatting on save gives the same
  file as the project's command, and each task runs.
- **Evolution** applies the same rules to what the repository has, and lists for removal what fails them.

### 14. Persistence and audit

- **Files changed:** the pieces in [Contract](#contract), and in an adopter's repository the files each
  approved change list names.
- **Audit:** N/A, git records every change.
- **Events:** N/A.

---

## Errors

| Code | When | Message |
| --- | --- | --- |
| Finding of `docs check` | A `folders` value names nothing under `docs/` | "`folders` names `\<value\>`, which does not exist under `docs/`" |
| Finding of `docs check` | A key of `folders` is not a path of the structure | "`folders` has the key `\<key\>`, which is not a path of the docs structure" |
| Finding of `docs check` | A link in `presentation/` resolves outside it | "link to \<target\>: leaves the presentation docs, which are sent on their own" |
| Finding of `docs check` | A page of `presentation/` has no `covers` | "covers no source; list the docs or code it was written from under `covers` in its front matter" |
| `/tightship:share` stops | The repository has no presentation docs | "This repository has no presentation docs. Run the bootstrap command with `docs` to write them." |
| `/tightship:share` stops | A program is missing | "\<program\> is not installed, and \<format\> needs it. Install it with `\<command\>` and run the command again." |

`docs check` exits 1 on any finding. The two messages of `/tightship:share` are said word for word, in the
chat's language.

## Side Effects

- **Persistence:** `exports/` for `/tightship:share`; the approved change lists for `/tightship:bootstrap`.
- **Concurrency:** N/A, one agent session writes them. A file that already exists in `exports/` is replaced
  only after the adopter confirms.
- **Transaction:** each area of the bootstrap is one commit, so one can be reverted alone.

---

## Acceptance Scenarios (Gherkin)

### Scenario 1 — The notation is picked by the question (happy path)

```gherkin
Given the built plugin in a supported harness
When the adopter asks for a diagram of how a vacation request is approved
Then the agent loads diagrams and opens bpmn.md and the file of the project's drawing tool only
And the diagram names no database, queue, or technology
And the agent looks at the rendered image before handing it over
```

### Scenario 2 — A rule with several conditions

```gherkin
Given a business rule that depends on three conditions
When the agent documents it
Then it writes a decision table, and no flowchart
```

### Scenario 3 — Nothing in the box answers (exception)

```gherkin
Given a question no notation of the skill answers
When the agent has to draw it
Then it proposes another notation with its reason and waits for the adopter
```

### Scenario 4 — A type of diagram in Mermaid

```gherkin
Given a bootstrap where the adopter answered the drawing tool question with "sequence in Mermaid"
When the agent draws a sequence and a C4 container diagram
Then the sequence is a Mermaid block and the container diagram is a .drawio.svg
```

### Scenario 5 — Folder names in Portuguese (happy path)

```gherkin
Given a repository whose docs are in Portuguese and whose docs/README.md maps system to sistema
And a page under docs/sistema/ with no covers
When tightship docs check runs
Then it reports the page and exits with code 1
```

### Scenario 6 — No folder map

```gherkin
Given a repository whose docs/README.md has no folders
When tightship docs check runs
Then the English names apply, and docs/specs/ and docs/product/roadmap/sprints/ get only the link check
```

### Scenario 7 — A folder map that names nothing (exception)

```gherkin
Given a docs/README.md that maps system to a folder that does not exist
When tightship docs check runs
Then it reports "`folders` names `<value>`, which does not exist under `docs/`" and exits with code 1
```

### Scenario 8 — A presentation page links inside the project (exception)

```gherkin
Given docs/presentation/scope.md with a link to ../product/requirements/README.md
When tightship docs check runs
Then it reports "link to ../product/requirements/README.md: leaves the presentation docs, which are sent on their own"
And exits with code 1
```

### Scenario 9 — A presentation page with no source (exception)

```gherkin
Given docs/presentation/README.md with no covers
When tightship docs check runs
Then it reports "covers no source; list the docs or code it was written from under `covers` in its front matter"
And docs/presentation/manual/README.md with no covers is not reported
```

### Scenario 10 — The docs for the lay reader (happy path)

```gherkin
Given a repository the adopter bootstraps with presentation docs confirmed
When the bootstrap ends
Then the overview has at most 400 words, and the scope and how it works at most 800 each
And none of them names a technology, a requirement ID, or an unexplained acronym
And the site of zensical.client.toml builds with exit code 0
```

### Scenario 11 — The technical sheet

```gherkin
Given the same repository
When the technical sheet is read
Then it has at most 2,000 words and the C4 context and container diagrams
And it holds no server address, known flaw, risk, technical debt, code path, or ADR
```

### Scenario 12 — The closeout names a presentation page

```gherkin
Given a presentation page whose covers lists a requirements file
When a diff changes that file and the adopter runs the closeout command
Then the page is named, with "updated at <path>" or "still holds"
```

### Scenario 13 — The team validates a process and its requirements

```gherkin
Given a project where a request passes through three people
When its docs are written
Then docs/product/processes/ has its page with the BPMN diagram and links to the requirements it gave rise to
And each of those requirements states no field type, error code, or call between parts
And permissions.md has one row per action and one column per role
```

### Scenario 14 — No business process (alternative)

```gherkin
Given a project where no one hands work to anyone
When its docs are written
Then docs/product/processes/ does not exist and docs/product/README.md says why in one line
```

### Scenario 15 — A document outside the core needs a reason

```gherkin
Given a project with one building block and no database
When the bootstrap proposes the docs
Then the list has no component, class, state, Chen, or crow's foot diagram
And every document outside the core has its reason next to it
```

### Scenario 16 — Send a page to a secretary (happy path)

```gherkin
Given presentation docs
When the adopter runs /tightship:share for a secretary, about security, in PDF
Then the text is shown in the chat and no file exists until the adopter approves it
And exports/ then holds the PDF, with every fact in it present in docs/presentation/
And git shows no change
```

### Scenario 17 — Word and slides with the organization's template

```gherkin
Given a .docx and a .pptx in docs/assets/templates/
When the adopter asks for Word, and then for slides
Then each file has the template's header, fonts, and colors
And each diagram shows as an image
```

### Scenario 18 — A fact the docs lack (alternative)

```gherkin
Given a request about cost, which no presentation page covers
When the adopter runs /tightship:share
Then the command names the missing fact and the page that should hold it
And waits for the adopter to complete it or to send without it
```

### Scenario 19 — Nothing to send, or no program (exception)

```gherkin
Given a repository with no presentation docs
When the adopter runs /tightship:share
Then it says "This repository has no presentation docs. Run the bootstrap command with `docs` to write them." and stops
And given presentation docs that embed a .drawio.svg diagram and no draw.io installed, it says "draw.io is not installed, and <format> needs it. Install it with `<command>` and run the command again." and writes nothing
```

### Scenario 20 — Update one area (happy path)

```gherkin
Given a repository on the workflow with the docs outdated and the editor up to date
When the adopter runs /tightship:bootstrap
Then a table shows the state of the five areas and nothing is written
And when the adopter picks docs, only the docs' questions are asked and only docs change, in one commit
```

### Scenario 21 — Go straight to an area

```gherkin
Given a repository on the workflow
When the adopter runs /tightship:bootstrap editor
Then only the editor is compared, and no question about stack, branches, or language is asked
```

### Scenario 22 — An AGENTS.md from elsewhere (alternative)

```gherkin
Given a repository with code, an AGENTS.md, no gates skill, and no docs in the workflow's structure
When the adopter runs /tightship:bootstrap docs
Then the command says the repository is not on the workflow yet and takes the detection path
And the AGENTS.md is read as a source
```

### Scenario 23 — Migrate the docs

```gherkin
Given a repository whose docs follow ADR 0005, with client-docs/
When the adopter approves the change list of the docs area
Then every folder is where the table of Rule 11 says, and no file of the old place is lost
And tightship docs check exits with code 0
And before the approval nothing had moved
```

### Scenario 24 — Extensions that serve (happy path)

```gherkin
Given a project with Tailwind, ESLint, and GitHub Actions workflows
When the bootstrap proposes the editor setup
Then the list has Tailwind and ESLint, each with what is missed without it and its settings
And it does not have the GitHub Actions extension
And every setting written exists in its extension's manifest
```

### Scenario 25 — Tasks only where they are missing

```gherkin
Given a project with a package.json and another with Gradle only
When each is bootstrapped for VS Code
Then the first gets only the task that opens the docs
And the second also gets the tasks that run, test, and check the app, and each one runs
```

### Scenario 26 — This repository

```gherkin
Given this repository after the epic
When its gates run
Then every one exits 0 with the docs in the new structure
And its .vscode/extensions.json does not recommend the GitHub Actions extension
```

### Scenario 27 — A folder with no entry of its own (alternative)

```gherkin
Given a docs/README.md that maps product to produto and has no entry for the sprints
And a TODO in a page of docs/produto/roadmap/sprints/
When tightship docs check runs
Then the page gets only the link check, and the TODO is not reported
```

### Scenario 28 — A folder map with an unknown key (exception)

```gherkin
Given a docs/README.md that maps sytem to a folder that exists
When tightship docs check runs
Then it reports "`folders` has the key `sytem`, which is not a path of the docs structure" and exits with code 1
```

---

## Architecture impact

- **Canonical content** (`building-blocks/canonical-content.md`): the `diagrams` skill and the `share`
  command are new.
- **tightship binary** (`building-blocks/tightship-binary.md`): `docs check` reads the folder names from
  `docs/README.md` and checks the presentation docs, and `docs export` generates PDF (with per-page PNG
  previews), `.docx`, and `.pptx` locally through embedded Typst and OOXML packaging.
- **Deployment, runtime, and concepts:** no change. `tightship docs export` runs locally inside the plugin's
  binary; draw.io CLI is invoked only when selected presentation pages embed `.drawio.svg` diagrams.

## Data model impact

`access-patterns.md`: the check of the docs reads the folder names first. No entity changes: `folders` is
front matter of the adopter's own docs.

## Out of Scope

- **Meeting agendas and minutes**: the maintainer named no need for them.
- **Costs, deadlines, and project status in the presentation docs**: not asked for; `/tightship:share` names
  the gap when a request needs them.
- **Sending the file** by email or to any system: the adopter sends it.
- **Elaborate slide design**: the slides carry title, topics, and image.
- **SysML and other hardware notations**: Rule 6 lets the agent propose one.
- **Turning off an editor's AI features**: it is one person's preference, not the project's.
- **The skills drafted in another repository** keep that repository's conventions there. Only the rules of
  each standard come here, in English, with four conventions of the BPMN draft: how an activity, an event,
  and a gateway are named, and the limit of 10 activities per level.
- **The pieces this epic does not touch** stay in [#198](https://github.com/ATNexusLab/tightship/issues/198).
- **GitLab**: [#188](https://github.com/ATNexusLab/tightship/issues/188) owns it.

## Task Breakdown

| # | Issue | Title | Scope | Acceptance criterion | Depends on |
| --- | --- | --- | --- | --- | --- |
| 1 | [#174](https://github.com/ATNexusLab/tightship/issues/174) | Pick each diagram by the question it answers | `content/skills/diagrams/` (new, 11 files); the Diagrams section of `content/skills/project-docs/SKILL.md` moves there, and `content/commands/{bootstrap,spec,closeout}.md`, the commands that draw or check a diagram, load the new skill; `content/skills/technical-writing/SKILL.md`, which names the owner of the diagrams; the conceptual diagram of `docs/system/data-model/`, redrawn; the three C4 diagrams of `docs/system/architecture/`, redrawn; the skill count in `docs/guides/release/checklist.md`. Takes over #174 | Scenarios 1 to 3 | — |
| 2 | [#203](https://github.com/ATNexusLab/tightship/issues/203) | Lay the docs out by reader, in the repository's language | `content/skills/project-docs/`; the 7 files of `content/` that name `docs/work/`; `tightship/src/docs/` (`repository.rs`, `check/`, `coverage/`) and `tightship/tests/docs.rs`; a `folders` map in this repository's `docs/README.md` that keeps `docs/work/` valid until task 8 | Scenarios 5 to 9, 27, and 28 | 1 |
| 3 | [#204](https://github.com/ATNexusLab/tightship/issues/204) | Write the docs the team validates | `content/skills/requirements-engineering/SKILL.md`, `content/skills/spec-writing/`, `content/skills/api-design/SKILL.md`, `content/commands/{requirements,spec,closeout}.md`, the process page in `content/skills/project-docs/` | Scenarios 13 and 14 | 2 |
| 4 | [#205](https://github.com/ATNexusLab/tightship/issues/205) | Write the docs that leave the project | `content/skills/project-docs/presentation.md` (replaces `client-docs.md`), the 5 files of `content/` that name `client-docs/`, `content/commands/closeout.md` | Scenarios 10 to 12 | 2, 3 |
| 5 | [#206](https://github.com/ATNexusLab/tightship/issues/206) | Send the docs as PDF, Word, or slides | `content/commands/share.md` (new), and its row in `docs/guides/release/checklist.md` | Scenarios 16 to 19 | 4 |
| 6 | [#207](https://github.com/ATNexusLab/tightship/issues/207) | Bootstrap one area at a time | `content/commands/bootstrap.md`, split into a part per area | Scenarios 4, 15, and 20 to 23 | 1, 4 |
| 7 | [#208](https://github.com/ATNexusLab/tightship/issues/208) | Recommend only the extensions that serve, configured | The editor part of `content/commands/bootstrap.md` | Scenarios 24 and 25 | 6 |
| 8 | [#209](https://github.com/ATNexusLab/tightship/issues/209) | Move this repository to the new structure | `docs/work/` (46 pages moved) and the 53 files of the repository that link into it or name it; the 6 use case diagrams and the 8 docs that name them; `.vscode/`, `zensical.toml` | Scenario 26 | 5, 7 |
