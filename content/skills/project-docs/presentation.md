# Presentation docs

The docs that leave the project, for two readers outside it: the **lay reader** (a client, a manager, or a
secretary who knows neither the project nor its technology) and the **outside engineer** (a tech lead or
another organization's IT). Every page is written in the language `{{command:bootstrap}}` confirmed for
whoever receives them, whatever language the repository uses. Folder and file names follow
[`folder-names.md`](folder-names.md).

## Structure

```text
docs/presentation/
  README.md                overview, for the lay reader (at most 400 words)
  scope.md                 what is in, what is out and why, and the phase of each part (at most 800 words)
  features.md              what each kind of user can do, with the screens
  how-it-works.md          the parts, the systems it talks to, and how data is protected (at most 800 words)
  technical-sheet.md       for the outside engineer: architecture, technologies, integrations,
                           infrastructure, security, and personal data (at most 2,000 words)
  manual/                  written once someone outside the team uses the system (Diátaxis)
    README.md              index of the manual; the only page exempt from `covers`
    getting-started.md     tutorial: one path from first access to the first task done
    <task>.md              how-to guide: one page per task a user performs
    environments.md        reference: each public environment URL and what it is for
  assets/
    images/                copies of screens and C4 diagrams shown by these pages
    stylesheets/           docs-theme.css, image-viewer.css, pdf-export.css
    javascripts/           image-viewer.js, pdf-export.js
zensical.client.toml       the client site's config, at the repository root
```

A folder or page the project does not have yet, such as `manual/` before outside users exist, is omitted and
noted in one line in its parent `README.md`.

## Rules

- Link nothing outside `docs/presentation/` except web addresses. Because the folder can be sent on its own,
  restate any fact from the project docs in the reader's words instead of linking into `product/` or
  `system/`. `tightship docs check` reports any link that leaves `presentation/`.
- Every page except `manual/README.md` opens with `covers` in its YAML front matter, listing the
  requirements, architecture pages, or code paths it was written from ([`covers.md`](covers.md)). Any change
  to a covered source updates the affected pages in the same pull request, and `{{command:closeout}}` names
  them through `tightship docs affected`.
- Follow plain language by [ISO 24495-1](https://www.iso.org/standard/78907.html): give the reader what they
  need, make it easy to find, write clearly on the first pass, and keep it usable. Use direct order, short
  sentences, and active verbs, and explain every acronym where it first appears.
- Keep technology out of lay-reader pages. `README.md`, `scope.md`, `features.md`, `how-it-works.md`, and
  `manual/` name no framework, language, database, queue, or protocol. `technical-sheet.md` names them for the
  outside engineer.
- Never include a requirement ID, epic, milestone, sprint, ADR, code path, internal server address (IP,
  hostname, port, database or cluster endpoint), known flaw, risk, or technical debt. Public web URLs that
  users open in a browser belong only in `manual/environments.md`.
- Mark unfinished work by phase. Anything not yet built or released appears only with its phase (such as
  "Phase 2" or "Planned").
- Copy screens from `docs/product/design/pages/` and C4 diagrams from `docs/system/architecture/diagrams/`
  into `docs/presentation/assets/images/`. Embed the C4 context diagram in `how-it-works.md`, and both C4
  context and container diagrams in `technical-sheet.md`. When the presentation language differs from the
  repository's docs, or the internal diagram carries a milestone or internal label, adapt the copy in
  `assets/images/` using `{{skill:diagrams}}` (loaded with {{capability:skill-tool}}). A project with no
  interface has no screen images.
- Aim for ~400 words per page where practical. Hard ceilings: `README.md` at most 400 words; `scope.md` and
  `how-it-works.md` at most 800 words each; `technical-sheet.md` at most 2,000 words. `manual/` pages target
  ~400 words each; `features.md` keeps each entry short and grows with the project's features and screens.

## Templates

Write headings and prose in the presentation docs' language. Every template below except `manual/README.md`
starts with `covers` listing the repository paths it was written from.

### `README.md` — overview (at most 400 words)

```markdown
---
covers:
  - docs/product/requirements/overview.md
---

# <Product name>

<What the product does, in one short paragraph, for someone who knows neither the project nor its technology.>

## Who uses it

- **<User group>:** <what they do with the product>.

## What it delivers

<The main outcomes grouped as users see them. Mark anything not yet delivered with its phase.>

## Where to go next

- [Scope](scope.md) — what is included, what is left out, and the phase of each part
- [Features](features.md) — what each kind of user can do
- [How it works](how-it-works.md) — the parts, external systems, and data protection
- [Technical sheet](technical-sheet.md) — architecture, technologies, integrations, and security
- [Manual](manual/README.md) — getting started and step-by-step tasks
```

Drop the `Manual` line when `manual/` does not exist yet, and add one line stating why.

### `scope.md` — scope (at most 800 words)

```markdown
---
covers:
  - docs/product/requirements/overview.md
  - docs/product/roadmap/README.md
---

# Scope

<One sentence stating the boundary of the product.>

## What is included

| Part | What it covers | Phase |
| --- | --- | --- |
| <Part name> | <Plain description of what this part does> | <Delivered / Phase 2> |

## What is excluded

| Excluded | Why |
| --- | --- |
| <Capability left out> | <Reason or planned phase> |
```

### `features.md` — features

```markdown
---
covers:
  - docs/product/requirements/functional/**
  - docs/product/requirements/permissions.md
---

# Features

<One sentence introducing what users can do.>

## Summary

| Feature | What it does | Who can use it | Phase |
| --- | --- | --- | --- |
| <Name users know it by> | <One line> | <User roles> | <Delivered / Phase 2> |

## <User role or area>

### <Feature name>

<What the user accomplishes in two or three short sentences. Note the phase if not yet delivered.>

![<Screen description>](assets/images/<screen-file>.png)
```

Omit screen images when the project has no user interface.

### `how-it-works.md` — how it works (at most 800 words)

```markdown
---
covers:
  - docs/system/architecture/README.md
  - docs/system/architecture/concepts/**
---

# How it works

<Plain summary of how the system operates, with no technology names.>

![System context](assets/images/context.drawio.svg)

## The parts

- **<Part name>:** <what it does in plain language>.

## Systems it talks to

| External system | What is exchanged | Why |
| --- | --- | --- |
| <System name> | <Information sent or received> | <Purpose for the user or organization> |

## How data is protected

<Plain explanation of who can access what, how records stay private and safe, and how backups work, with no
technology names or server addresses.>
```

### `technical-sheet.md` — technical sheet (at most 2,000 words)

```markdown
---
covers:
  - docs/system/architecture/**
  - docs/system/data-model/storage.md
---

# Technical sheet

<Two sentences introducing the system for an outside engineer.>

## Architecture

<Architectural style and how the main building blocks collaborate.>

![System context](assets/images/context.drawio.svg)

![Containers](assets/images/containers.drawio.svg)

## Technologies

| Layer | Technology | Role |
| --- | --- | --- |
| <Application / Data / Messaging> | <Technology name> | <What it handles> |

## Integrations

| External system | Protocol or format | Direction | Purpose |
| --- | --- | --- | --- |
| <System name> | <HTTPS JSON / Webhook / SFTP> | <Inbound / Outbound / Both> | <What flows> |

## APIs

<Contract format (OpenAPI or AsyncAPI), authentication mechanism, and main capabilities.>

## Infrastructure

<Hosting model, environments, scaling, and backup strategy. State no server addresses, IPs, ports, or private
endpoints.>

## Security and access

<Authentication, authorization model, encryption in transit and at rest, and audit logging. State no known
flaws, risks, or technical debt.>

## Personal data

<Categories of personal data processed, legal or operational purpose, retention and deletion principles, and
access controls.>
```

Drop `## APIs` when the project offers no API.

### `manual/` — user manual (Diátaxis)

Written once someone outside the team uses the system. Every page in `manual/` is one of the four Diátaxis
types (tutorial, how-to guide, reference, or explanation), named in `manual/README.md`.

`manual/README.md` (exempt from `covers`):

```markdown
# Manual

| Page | Type | What it covers |
| --- | --- | --- |
| [Getting started](getting-started.md) | Tutorial | First access through the first completed task |
| [<Task name>](<task>.md) | How-to guide | <When a user runs this task> |
| [Environments](environments.md) | Reference | Public web addresses and what each environment is for |
```

`manual/getting-started.md` (tutorial):

```markdown
---
covers:
  - docs/product/requirements/functional/**
---

# Getting started

<What the reader will have done at the end, in one sentence.>

## Before you start

<The access, account, or device the reader needs, and where to get it.>

## 1. <First step, as an action>

<What to do, and what the reader sees when it worked. Add a screen image from `../assets/images/` where it
helps.>

## <N>. <Last step>

## Next

<The task pages a new user reads next.>
```

`manual/<task>.md` (how-to guide):

```markdown
---
covers:
  - docs/product/requirements/functional/<area>.md
---

# <Task, as an action: "Issue an invoice">

<When a user does this, in one sentence.>

1. <One action per step, naming each screen and control as the system shows them.>
2. <Next action.>

**Result:** <what the user sees when the task is done.>

**If something goes wrong:** <each likely problem, with what to do.>
```

`manual/environments.md` (reference — list only public web URLs users open in a browser, never internal
server addresses, IPs, or private endpoints):

```markdown
---
covers:
  - docs/system/architecture/deployment.md
---

# Environments

| Environment | Public URL | What it is for |
| --- | --- | --- |
| <Production> | <https://...> | <Who uses it, and for what> |
```

## The client site

The client site serves only the presentation docs, separate from the internal site: its own config, its own
build output, never deployed by the repository. How recipients receive the built site is the adopter's call.

`zensical.client.toml`, at the repository root, copies this skill's `zensical.toml` with these keys changed so
both sites load the same stylesheets and scripts:

| Key | Value |
| --- | --- |
| `site_name` | `"<Product>"` |
| `docs_dir` | `"docs/presentation"` (or `"docs/<mapped name>"` from [`folder-names.md`](folder-names.md), such as `"docs/apresentacao"`) |
| `site_dir`, added under `[project]` | `"client-site"` |
| `logo`, `favicon` | `"assets/images/<logo file>"`, `"assets/images/<favicon file>"` |
| `language`, added under `[project.theme]` | `"<presentation language code>"` |
| Each `toggle.name` | The same sentence, in the presentation language |

- Copy the internal site's theme, logo, image viewer, and PDF export into `docs/presentation/assets/`:
  `docs-theme.css` with the product's tokens, the logo and favicon from the brand, and the viewer and export
  strings in the presentation language. A project with no interface keeps the Zensical defaults and drops the
  logo and favicon lines.
- Put `client-site/` in `.gitignore`.
- **One command opens it:** `uvx zensical==<version> serve -f zensical.client.toml -a localhost:8001 --open`,
  on its own port so both sites run at once, with the same pinned version as the internal site. The editor
  setup runs it as the `docs: serve client` task.
- **Before handing it over:** `uvx zensical==<version> build -f zensical.client.toml` exits 0,
  `tightship docs check` exits 0 (verifying `covers` and that no link leaves `presentation/`), a crawl of the
  built site finds no broken link, anchor, or image, and both themes pass the check the internal site passes.
