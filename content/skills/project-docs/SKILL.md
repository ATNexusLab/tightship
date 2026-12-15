+++
name = "project-docs"
description = "Use when creating docs/ or changing its structure: folders, global docs, the docs site, or presentation docs."
+++

# Project Docs

Everything under `docs/` is written for people. Big files do not get read, so every doc is a **folder of
small files**, one subject each, with a `README.md` as the folder's index. GitHub shows that `README.md`
when the folder opens, VS Code shows the tree, and the local docs site turns the same folders into a
sidebar with search. Nothing is written twice for any of the three.

Every project is documented as if a team depended on it, even with one person on it: working alone is not
a reason to skip what needs documenting. The repo keeps the global docs below, and every feature keeps its
spec; a feature's PR updates the global docs it changes, so any part reads alone or against the whole.

**Scope.** This skill decides the folders, each doc type's standard, and the site. The diagrams are
`{{skill:diagrams}}`. Whether a doc should exist and where a fact lives is `{{skill:technical-writing}}`;
the style of the prose is `{{skill:prose-editing}}`.

## Standards

Each doc type follows one standard, chosen in this order: a global standard the industry already uses,
then ISO, then the convention of the doc's ecosystem, and our own convention only where none of those
exists. A doc type missing from the table is chosen by the same order.

| Doc type | Standard | Rung |
| --- | --- | --- |
| SRS | ISO/IEC/IEEE 29148 and the ISO/IEC 25010 quality model, with [SemVer](https://semver.org/) on the document | ISO |
| SRS changelog | Keep a Changelog, as `{{skill:requirements-engineering}}` sets it | ecosystem |
| Business processes | ours, [`processes.md`](processes.md); its diagram in BPMN (`{{skill:diagrams}}`) | own |
| Architecture | [arc42](https://arc42.org/overview) sections | global |
| API contracts | [OpenAPI](https://spec.openapis.org/oas/latest.html) for HTTP, [AsyncAPI](https://www.asyncapi.com/docs/reference/specification) for messages and events (`{{skill:api-design}}`) | global |
| Diagrams | the notation `{{skill:diagrams}}` picks for the question | by notation |
| Design tokens | the names and types of the [Design Tokens Format 2025.10](https://www.designtokens.org/TR/2025.10/) (W3C DTCG), in a Markdown table | global |
| Brand, screens | ours; a screen cites [ISO 9241-161](https://www.iso.org/standard/85790.html) for its components | own |
| Sprints | the [Scrum Guide 2020](https://scrumguides.org/scrum-guide.html): Sprint Goal, Product Goal, Definition of Done | global |
| Roadmap | ours: milestones, then epics | own |
| Feature spec | ours, `{{skill:spec-writing}}`; its scenarios in [Gherkin](https://cucumber.io/docs/gherkin/reference/) | own |
| ADR | [Nygard's format](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions), plus `Alternatives considered` | global |
| User-facing pages, in `guides/` | [Diátaxis](https://diataxis.fr/): each page is a tutorial, a how-to guide, a reference, or an explanation; a page that mixes two is split, and the folder's index names each page's type | global |
| Presentation docs | [ISO 24495-1](https://www.iso.org/standard/78907.html) (plain language) for every page, and [Diátaxis](https://diataxis.fr/) for the manual, in [`presentation.md`](presentation.md) | ISO / global |
| README, runbook | ours, `{{skill:technical-writing}}` | own |

## Structure

Each folder of `docs/` answers to one reader, and what can leave the project sits in one of them. The names
below are the English ones. Docs in another language name their folders in it, as
[`folder-names.md`](folder-names.md) sets; read that file when the docs are not in English or
`docs/README.md` has `folders`.

```text
docs/
  README.md                      map of the documentation; how to open the local site
  presentation/                  whoever is outside the project: what can be sent as it is
    README.md                    overview
    scope.md                     what is in, what is out and why, the phase of each part
    features.md                  what each kind of user can do, with the screens
    how-it-works.md              the parts, the systems it talks to, how data is protected
    technical-sheet.md           for the outside engineer: architecture, technologies, security
    manual/                      getting-started.md, one page per task, environments.md
    assets/                      copies of screens and C4 diagrams the pages show, and the client site's files
  product/                       the team: what the product must be — living
    README.md
    processes/                   one page per business process
      diagrams/process-<name>.drawio.svg
    requirements/                the SRS — `{{skill:requirements-engineering}}`
    design/
      README.md                  the design tool the repo adopted, and the index
      brand/                     description, brand book, logo, banner and every brand asset
      tokens.md                  the design tokens, and where the app's source of them lives
      pages/<feature>/<page>.md  one screen: its exported image and its specification
    roadmap/
      README.md                  milestones → epics, and requirement coverage
      estimation.md              velocity per sprint and the estimates that missed
      sprints/sprint-NN.md       one sprint: plan, baseline, estimate, result — history
  system/                        the developer: how the system is built — living
    README.md
    architecture/                arc42 sections, C4 diagrams — see `system/architecture/`
      README.md                  goals, context and scope, solution strategy, and the index
      building-blocks/           the system decomposed, one file per building block
      runtime/                   scenarios, end to end across every layer
      deployment.md              where every building block runs
      concepts/                  crosscutting concepts, one file each
      risks.md                   risks and technical debt
      diagrams/<topic>.drawio.svg
    data-model/
      README.md                  conceptual and physical models, invariants, and the entity index
      access-patterns.md
      storage.md                 engine, indexes, policies, migrations — or files on disk
      diagrams/<topic>.drawio.svg
  specs/<slug>.md                the developer: one feature in depth — history (or <epic>/<feature>.md)
  decisions/NNNN-<slug>.md       the developer: ADRs — never edited once accepted
  guides/                        whoever installs, operates, or releases; each page one Diátaxis type
    README.md
    <subject>/                   one folder per subject, such as install/
  assets/
    stylesheets/                 the local site's docs-theme.css, image-viewer.css, pdf-export.css
    javascripts/                 the local site's image-viewer.js, pdf-export.js
    templates/                   the organization's templates of the files to send
```

- **`presentation/` stands alone.** It links nothing outside itself but web addresses, so the folder can be
  sent as it is. Each page but `manual/README.md` lists in `covers` the docs or the code it was written from.
  Templates, rules, word budgets, and the client site: [`presentation.md`](presentation.md).
- **One file, one subject**, readable in one sitting. A file that grows a second subject splits.
- **Every folder has a `README.md`**: what the folder holds and a linked list or table of its files.
  `assets/` and its folders are the exception: they hold the site's files, never a page.
- **Links are relative** (`../../system/architecture/README.md`), so they work on GitHub, in VS Code,
  and on the site.
- A level the project does not have is one line in the parent `README.md` saying why, not an empty file.
  A group with no folder left in it is dropped, and `docs/README.md` says why.

Docs on a previous structure are moved by [`previous-layouts.md`](previous-layouts.md), read only for that
move.

## Documents per reader

A project gets the second column whole. A document of the third enters when its case exists, and the reason
is said to the adopter.

| Reader | Always | When the case calls for it |
| --- | --- | --- |
| Lay reader: a client or a manager, who knows neither the project nor its technology | Overview, scope, features, how it works | The manual, once someone outside the team uses the system |
| Outside engineer: knows the technology and not the project | Technical sheet | The list of APIs in it, when the project offers one |
| Team: processes, requirements, and product, who do not program | Requirements with their rules, glossary, and permissions; roadmap | Processes, when people hand work to each other; design, when there is an interface; a decision table, a user flow, or a service blueprint, when its question exists |
| Developer | C4 context and container, a page per building block, deployment, specs, ADRs; the tables, when there is a database | C4 component for a block complex inside; sequence for a flow across blocks; states for a lifecycle with rules; classes for an object-oriented domain; Chen when the entities are discussed before the tables |

## What each doc owns — one source per fact

| Doc | Owns | Never holds |
| --- | --- | --- |
| `presentation/` | What the project is, for whoever is outside it | A requirement ID, an ADR, a code path, a server address, a known flaw or risk |
| `product/processes/` | How people hand work to each other, and what the system changes in it | Databases, queues, names of technology |
| `product/requirements/` | The versioned SRS: requirement IDs, attributes, acceptance criteria | Design |
| `product/design/` | The brand, the tokens, and every screen grouped by feature | A resource the code ships — it lives in the app's own folder |
| `system/architecture/` | The map: what exists, how it talks, which milestone builds it | The checkable import rules — `AGENTS.md` → Architecture |
| `system/data-model/` | Entities, relations, invariants, storage | Feature behavior |
| `decisions/` | Why an architectural choice was made | The current map |
| `product/roadmap/` | Milestones → epics, requirement coverage, each sprint's plan and dated result, the velocity history | Item status — issues, the GitHub Project, and GitHub Milestones own it |
| `specs/` | One feature in depth | Anything global |
| `guides/` | What a user follows to install, use, or operate the product | How the system is built |

A doc that restates another is replaced by a link, except in `presentation/`, whose reader cannot follow
one. `{{skill:technical-writing}}` still decides whether a doc should exist at all. A doc that describes
code names it under `covers`: [`covers.md`](covers.md).

## `system/architecture/`

**Standard:** the section structure of **arc42**, drawn with the **C4 model**. Both are independent of
any architecture style.

**The content is inferred, never prescribed.** The building blocks, scenarios, and concepts come from the
architecture decided in the repo — its `AGENTS.md` Architecture section, its ADRs, and in detection its
code — and are named with that architecture's own vocabulary. This skill names no style, no layer, and no
kind of component. **Coverage is the whole system,** from infrastructure to interface: every part the
system has is documented somewhere below, and a section it lacks is one line in `README.md` saying why.

| arc42 section | Where |
| --- | --- |
| 1. Introduction and goals | `README.md` — the goal in one paragraph; quality goals link to `../../product/requirements/` NFRs |
| 2. Constraints | a link to `../../product/requirements/overview.md` |
| 3. Context and scope | `README.md` — C4 context diagram, and every external actor and system with what flows |
| 4. Solution strategy | `README.md` — the decided style and key technology choices, each linking its ADR |
| 5. Building block view | `building-blocks/` |
| 6. Runtime view | `runtime/` |
| 7. Deployment view | `deployment.md` |
| 8. Crosscutting concepts | `concepts/` |
| 9. Architecture decisions | a link to `../../decisions/` |
| 10. Quality requirements | a link to `../../product/requirements/` NFRs |
| 11. Risks and technical debt | `risks.md` |
| 12. Glossary | a link to `../../product/requirements/glossary.md` |

- **`building-blocks/`** — `README.md` holds the C4 container diagram and a table: block · technology ·
  responsibility · talks to (protocol) · milestone · link. One file per block: its job, what it never
  does, its inner blocks (C4 component diagram and table), and what someone needs to change it safely.
  The sections of a block's file come from what that block is.
- **`runtime/<scenario>.md`** — one scenario the architecture must get right, end to end across every
  block it crosses: numbered steps, each naming the block that acts and whom it talks to.
- **`deployment.md`** — every environment and where each block runs in it, with the C4 deployment
  diagram; for software installed on the user's machine, how it is packaged and installed. Delivery —
  CI/CD, gates, release — lives here too, since it is how blocks reach their environments.
- **`concepts/<concept>.md`** — one per concept that cuts across blocks, named by the architecture.
  Security is always one of them.
- **`risks.md`** — each known risk or piece of debt: what it is, its consequence, and the issue that
  tracks it.

Everything not built yet is still drawn, marked with its milestone and dashed, so the map shows the whole
system from day one. A section that only describes something another doc owns is a link, never a copy.

## `system/data-model/`

The method — access patterns first, identity, invariants — is `{{skill:database-design}}`. This folder is its
record.

- `README.md` — the physical model diagram, the invariants, and a table: entity · one-line meaning ·
  milestone. The conceptual model, a Chen diagram, is added when the entities are discussed before the tables
  or the data is not in a database.
- **The physical model is always documented, as a diagram, never text.** It exists in every project with a
  database, however wide it gets, and no per-entity file or attribute table in Markdown restates it.
  `diagrams/physical.drawio.svg` is the model as the engine holds it: every table with its columns, types,
  nullability, primary key, foreign keys and unique constraints, and the cardinality of every relation.
- **It is drawn whole and per module.** `physical-<module>.drawio.svg` sits next to the complete diagram,
  never instead of it. A table another module owns appears there as a header-only box. Whoever changes a
  table changes the complete diagram and its module's.
- **The physical diagram is read from the database, never from the docs or from memory.** Apply the
  migrations to a throwaway database, query its catalog for columns, types, nullability and constraints,
  and generate the draw.io XML from that. `README.md` states how many migrations were read and when.
- What a diagram cannot show — an invariant, a domain rule, what deleting a parent means — is one line
  under `Invariants` in `README.md`.
- `access-patterns.md` — operation · reads/writes · filter and order · expected volume.
- `storage.md` — a database: engine, indexes, row-level policies, migration path; the tables and keys
  are the physical diagram's. Files: path · format · written by · lifecycle.

## `product/processes/`

One page per business process where work passes from one person to another, written for the team with no
technology names. A project where no one hands work to anyone has no `processes/` folder, and
`product/README.md` says why in one line. The index and process page templates: [`processes.md`](processes.md).

## `product/design/`

The brand and every screen are documented here, and each one shows on the docs site itself. A project
with no interface says so in one line in `docs/README.md`, and has no `product/design/`.

- **The tool is the team's.** `design/README.md` names the tool the repo adopted, as its `AGENTS.md`
  records it, and the index of what follows. Before producing or changing a design, load the design skill
  the session has.
- **`brand/`** — the brand description, the brand book, and the logo, banner and every other brand asset.
  A copy the app ships lives in the app's own folder; this one is documentation.
- **`tokens.md`** — every token by layer (color, type, spacing, radius, shadow) with its value in light
  and dark, where it is applied, and the path of the app's own source of them. Each token is named by its
  DTCG path (`color.accent`, `font.display`) and its columns are DTCG types (`color`, `fontFamily`,
  `fontWeight`, `dimension`, `shadow`); colors are written as hex. The docs site's `docs-theme.css`
  carries the same values, and whoever changes a token changes both.
- **`pages/<feature>/<page>.md`** — one screen: the image exported from the design tool, embedded in the
  page, at phone width before desktop, then its specification — areas and what each is responsible for,
  states, and the tokens it uses. Its components follow ISO 9241-161, and the page names any it departs
  from and why. A page that exists only as an HTML file to open is not documented: the
  HTML, when the tool produces one, sits next to the page as its source, and the image is what the site
  shows. A feature's spec links its pages.

## `product/roadmap/`

Status lives on GitHub, never here: each issue's Status and `Sprint` in the Project, and each milestone
as a **GitHub Milestone** holding its epics and tasks. This folder holds the plan and its history.
Its templates, the velocity history included: [`roadmap.md`](roadmap.md).

## Diagrams

The notation, its rules, the drawing tool, and the export are `{{skill:diagrams}}`, loaded with
{{capability:skill-tool}} before a diagram is drawn, changed, or reviewed. This skill holds where each one
goes and its name:

- One diagram per file, in the `diagrams/` folder of the doc that owns it, embedded with a relative path; a
  diagram never sits in a folder shared by every doc.
- `system/architecture/diagrams/`: `context`, `containers`, `deployment`, `components-<block>`,
  `runtime-<scenario>`.
- `system/data-model/diagrams/`: `conceptual`, `physical`, their `-<module>` versions, and
  `states-<entity>`, which the `Invariants` of its `README.md` link.
- `product/processes/diagrams/`: `process-<name>`, embedded in the process's page.
- `presentation/assets/images/`: copies or adapted versions of `context` and `containers` for
  `how-it-works.md` and `technical-sheet.md` ([`presentation.md`](presentation.md)).
- A diagram drawn as text, such as a Mermaid block, sits in the page itself.

Which diagrams a project gets is in [Documents per reader](#documents-per-reader).

## Local docs site

Internal docs are read locally, never deployed: whoever can clone the repo runs the site. A public
documentation site, if the project has one, is a separate config and folder and never mixes with this
one.

- **Generator: Zensical** (MIT, the successor to Material for MkDocs). It builds the sidebar from the
  folders and uses each folder's `README.md` as the section page.
- `zensical.toml` at the repo root, copied from this skill's `zensical.toml` with its `<…>` filled: the
  light and dark schemes the reader toggles, both in the product's colors, the brand's logo and favicon,
  and the site's own stylesheets and scripts.

- **The site uses the product's colors and logo.** Copy `docs-theme.css` from this skill to
  `docs/assets/stylesheets/` and fill each scheme with the values of `product/design/tokens.md`. The logo
  is the brand version that reads on both themes. A project with no interface keeps the Zensical defaults
  and drops the logo and favicon lines.
- **One command opens the site:** `uvx zensical==<version> serve --open`, on `http://localhost:8000`, with
  the latest stable version from PyPI pinned. `docs/README.md` says it, and the editor setup the bootstrap
  writes, `.vscode/tasks.json` or `.zed/tasks.json`, runs the same command as its `docs: serve` task.
- **Every image opens in a viewer.** Clicking an image or a diagram on any page opens it full screen;
  the scroll wheel zooms at the cursor, dragging pans, a double click fits it back and Esc closes. A
  diagram readable only at column width is not delivered. Copy `image-viewer.js` from this skill to
  `docs/assets/javascripts/` and `image-viewer.css` to `docs/assets/stylesheets/`, and put its three
  strings in the language of the docs.
- **The docs export to PDF.** A header button opens the navigation as a checkbox tree, with shortcuts
  for this page, its section, and all docs, and keeps the last choice; export prints the chosen pages in
  order, in the light scheme, with a cover and contents. Copy `pdf-export.js` and `pdf-export.css` from
  this skill to the viewer's folders, and put the strings atop `pdf-export.js` in the language of the docs.
- **Both themes are verified.** On the served site, in light and in dark: the brand colors, every page's
  text and links, the logo, each diagram on its white card, the viewer — click, zoom, drag, fit,
  close — and the export dialog. A palette with no `media` ignores the system theme, so a browser
  forced dark still shows light: switch with the site's own toggle and confirm
  `body[data-md-color-scheme]` is `slate`.
- **`docs/README.md` is the home page.** A `docs/index.html` takes `/` from it and leaves the reader on
  a page with no sidebar and no search: it never exists.
- **Every folder the home page links to has its own `README.md`.** A link to a folder without one is a
  404 on the site, even though GitHub lists the folder.
- **A hand-written HTML page under `docs/` references nothing outside `docs/`.** The site serves only
  `docs_dir`, and it does not follow symlinks: an image or a stylesheet that lives elsewhere is copied
  next to the page, or drawn inline.
- **Before handing docs over, crawl the built site:** every page, every link, anchor and image, in a
  browser. `zensical build` reporting no issues does not cover the hand-written HTML pages.
- The build output `site/` is in `.gitignore`. `zensical new` also generates `.github/workflows/docs.yml`,
  a deploy workflow: never keep it.
