# The structure of `docs/`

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
