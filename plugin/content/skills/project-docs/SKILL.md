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

- **`presentation/`** — its rules, templates, and client site: [`presentation.md`](presentation.md).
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
| `product/roadmap/` | Milestones → epics, requirement coverage, each sprint's plan and dated result, the velocity history | Item status — the project host (issues, board, sprints, and native milestones) owns it |
| `specs/` | One feature in depth | Anything global |
| `guides/` | What a user follows to install, use, or operate the product | How the system is built |

A doc that restates another is replaced by a link, except in `presentation/`
([`presentation.md`](presentation.md)). `{{skill:technical-writing}}` still decides whether a doc should exist
at all. A doc that describes code names it under `covers`: [`covers.md`](covers.md).

## `system/`

`system/architecture/` by arc42 and C4, and `system/data-model/`: read [`system.md`](system.md) before
writing or realigning either.

## `product/processes/`

One page per business process where work passes from one person to another:
[`processes.md`](processes.md).

## `product/design/`

The brand, the tokens, and every screen: read [`design.md`](design.md) before writing or realigning them.

## `product/roadmap/`

Status lives on the project host, never here: each item's stage and sprint on the host, and each product
milestone on the host where supported (on GitLab Free, milestones serve sprints, so product milestones live
here). This folder holds the plan and its history. Its templates, the velocity history included:
[`roadmap.md`](roadmap.md).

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

Internal docs are read on a local site, never deployed: read [`site.md`](site.md) before creating, changing,
or checking it.
