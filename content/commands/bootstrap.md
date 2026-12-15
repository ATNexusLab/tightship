+++
name = "bootstrap"
description = "Set up a repository for the workflow, or update one area at a time: contract, skills, project, editor, and docs"
argument-hint = "[contract|skills|project|editor|docs | optional notes]"
invocation = "user"
+++

Set up the repository for the workflow, layered on top of the global contract, for: {{capability:arguments}}

This command manages five areas, each created on first run and updated alone on later runs:

1. **`contract`** — the repo's `AGENTS.md` files: one at the root, plus one per area (`apps/<app>/`, a
   monorepo workspace) with its own stack or conventions — {{capability:area-instructions}}. Area files keep
   the root's sections, scoped to the area, and never repeat or contradict the root.
2. **`skills`** — project skills in {{capability:project-skills-folder}}: `gates` and one skill per procedure
   of an area or step.
3. **`project`** — the repo's GitHub Project, labels, and integration branch.
4. **`editor`** — `.vscode/` for VS Code, `.zed/` for Zed, or both.
5. **`docs`** — the project and presentation docs from `{{skill:project-docs}}`, their diagrams from
   `{{skill:diagrams}}`, and their local docs sites.

If {{capability:arguments}} is one of those five area names, target only that area; any other text is a note
about the project. This command does not move code or open an ADR (`{{command:spec}}` owns ADRs, and
`{{command:sprint}}` owns the roadmap and sprints).

## 0. Path and routing

Decide which of the three paths applies before reading anything else:

- **Evolution** — the repository is already on the workflow: it has a `gates` project skill in
  {{capability:project-skills-folder}}, or it has docs in the workflow's structure, current
  (`docs/presentation/`, `docs/product/`, `docs/system/`, `docs/specs/`) or previous (`docs/work/`,
  `client-docs/`, `docs/architecture/`, `docs/data-model/`, `docs/requirements/`, `docs/design/`,
  `docs/roadmap/`).
- **Detection** — the repository has code and neither of those. Any `AGENTS.md` or
  {{capability:harness-instructions-file}} already present is read as a source, not treated as proof the repo
  is on the workflow. Architecture is *read and recorded as it is*, not rewritten; a divergence is noted.
- **Decision** — the repository is empty (no code and not on the workflow). Nothing is defaulted or carried
  over from another repository; every choice belongs to the adopter. The `gates` skill is written only once
  something runs; what cannot run yet stays in `Open` as declared pending.

State which path was chosen and why; the adopter may correct it. If an area name was passed on a repository
not yet on the workflow, state that the repository is not on the workflow yet and take its full path
(`detection` or `decision`) instead.

## 1. Diagnosis and area loop

In **evolution**, compare what the repository has against what each area writes today before changing any
file:

- **No area argument:** compare all five areas, show the table below with state `up to date`, `outdated`, or
  `missing`, and ask which areas to update. Write nothing before the answer.

```text
| Area | State | What changes |
| --- | --- | --- |
| docs | outdated | client-docs/ moves to docs/presentation/; docs/work/ is dissolved |
| editor | up to date | — |
```

- **Area argument given:** compare only that area, show its state and what changes, and skip questions
  belonging to other areas (for example, ask nothing about stack, branches, or language when running
  `editor`).

Run the selected areas — or all five on a first run (`detection` or `decision`) — in order: `contract` →
`skills` → `project` → `editor` → `docs`. Complete each area through all five steps before starting the next:

1. **Ask** — load `{{skill:grilling}}` with {{capability:skill-tool}} and ask, one decision at a time, only
   what is new or what the repository contradicts. Never re-ask what `AGENTS.md` or the repository files
   already settle. Any decision the adopter leaves open goes to `Open` and is never filled in.
2. **Approve** — show that area's change list before writing or mutating anything, with files or folders to
   delete listed apart from additions and edits. Wait for approval.
3. **Apply** — write or update the area's files, including any narrow pointer line that area owns in root
   `AGENTS.md` or `docs/README.md` (already named in its change list).
4. **Validate** — run that area's checks. Fix every failure before committing; never commit red.
5. **Commit** — commit that area alone in one Conventional Commit in the repository's commit language (pass
   the commit message through `{{skill:prose-editing}}`, loaded with {{capability:skill-tool}}; add no
   `Co-Authored-By:` trailer). Skip the commit for `project`, which changes no tracked files.

## 2. Area: `contract`

### Diagnose and detect

Find every `AGENTS.md` and {{capability:harness-instructions-file}} ({{capability:instruction-files-search}},
outside dependency folders) and check for other tools' instruction files (`.github/copilot-instructions.md`
and mirrors).

- **Evolution:** compare each file with the sections, 4,000-character limit, and exclusions below. In the
  change list, mark each existing block as kept, moved to a project skill by name, or cut because the
  repository shows it.
- **Detection:** inspect dependency manifests and lockfiles, toolchain, formatter, and type-checker config,
  container and orchestration files, CI workflows, migrations, and top-level source layout without assuming
  ecosystem names. Read any existing `AGENTS.md` or {{capability:harness-instructions-file}} as a source.
  Check branches (`git branch -r`, protection via `gh api`) and languages (README, code, commit subjects).
  Read the architecture with `{{skill:architecture-reading}}` (loaded with {{capability:skill-tool}}) in its
  pass order; on a codebase large enough that parallel reading repays its cost, propose
  {{capability:explore-agent}} with that lens, its model, effort, and token estimate, and wait for approval.

### Ask

- **Evolution and detection:** confirm detected stack, architecture as code shows it (and intended
  architecture when code does not reveal it), branches (including convention-only protection), and languages
  (when mixed), asking only what is new or contradicted.
- **Decision:** settle stack, programming languages and scripts, repo shape, architecture, branches, and
  languages one at a time.

### Write

Additive to the global contract — never repeat it. Each `AGENTS.md` is at most 4,000 characters, with these
sections in order:

- **Stack** — languages, frameworks, package manager, as confirmed; never versions the manifest states.
- **Programming languages & scripts** — required, never inferred from another repo: the language for
  application code and the language for new scripts.
- **Architecture** — modules, where each kind of code lives today, data flow, and ADRs behind it. Records
  reality or the adopter's choice; no pattern is a default, and it describes rather than commands.
- **Conventions** — repo-wide practices not shown by config (entry-point wiring, dev stack composition);
  never carried over from another project, never a lint rule, and never a single-area procedure.
- **Branches** — the integration branch every PR targets, and what reaches `main`.
- **Language** — the repo's language and every part that differs (code and file names, comments, docs,
  commits, branches, UI copy); the chat follows the harness setting.
- **Gotchas** — only traps observed in this repo that hold in every task; a single-area trap goes to its
  project skill.
- **Project skills** — one line per project skill: name and when it applies, never its text.

{{capability:instruction-files-migration}}

**Never put in `AGENTS.md`:**

- An aspirational rule (record reality; put intent in requirements or an ADR).
- Anything already in the global contract or a skill (reference it instead).
- A gate command, a single-area procedure, or an unrun command.
- A catalogue of rejected libraries (those belong in an ADR's `Alternatives considered`).
- Another tool's instruction file: never write `.github/copilot-instructions.md` or its mirrors, remove them
  in evolution, and disable framework auto-blocks in config.

### Validate

Confirm every `AGENTS.md` is 4,000 characters or fewer, names no gate command, repeats nothing from the
global contract, has clean structure, and holds no placeholder or TODO, and that no other tool's instruction
file remains.

## 3. Area: `skills`

### Diagnose and ask

Compare the skills in {{capability:project-skills-folder}} with the repo's actual commands, config, and
procedures, and check whether root `AGENTS.md` lists each one under **Project skills**. Ask to confirm
discovered gates (and any gate the language lacks, with its reason) and any area or step procedures that
belong in skills: release, running the app, subsystem gotchas, or the design tool and its sources when the
project has an interface.

### Write

Each skill is `<name>/SKILL.md` in {{capability:project-skills-folder}}, with `<name>` in lowercase words
joined by `-`, opening with `name` and `description` front matter stating when to use it:

- **`gates`** (for any repo with something to run) — every gate as its exact invocation from the repo's
  config and task runner, cheapest first: static analysis, type checking, formatting, build, tests, and how
  to run the app. Mark any gate the language lacks `n/a` with its reason.
- **Procedure skills** — one skill per procedure of an area or step discovered or agreed.
- {{capability:project-skill-pointer}}
- Update root `AGENTS.md` → **Project skills** in the same change list and commit.

### Validate

Run **every** gate in `gates` and report its exit code. A failing gate is removed or kept with its failure
stated in the skill — never left looking green; every `n/a` states why. Check front matter on each skill,
confirm no placeholder or TODO remains, and confirm every skill is listed under **Project skills** in root
`AGENTS.md`.

## 4. Area: `project`

### Diagnose and ask

Look before creating: `gh project list --owner <owner>`, the repo's linked projects, `gh label list`, and
`git branch -r`. Never create a second project when one already serves this repo. Settle only what is not
yet agreed: the branch model (an integration branch plus `main`, or `main` alone), the sprint length, and
the label set.

### Apply

- **Project** — titled after the repo and linked (`gh project create`, `gh project link`).
- **Status** — exactly Backlog (GRAY) · Todo (GREEN) · In Progress (YELLOW) · In Review (BLUE) · Staging
  (ORANGE) · Done (PURPLE), matching `{{command:sprint}}`. Read existing options with GraphQL
  (`options { id name color description }`). If all six match, leave the field alone. Otherwise call
  `updateProjectV2Field` passing every existing option's `id`, because `singleSelectOptions` replaces the
  whole list and drops Status from items whose option lost its `id`.
- **Sprint** — an Iteration field via `createProjectV2Field` (`dataType: ITERATION`) with the agreed sprint
  length.
- **Estimate** — a Number field via `gh project field-create --data-type NUMBER` holding 1, 2, 3, 5, or 8
  points; reuse if present.
- **Labels** — `epic`, one per commit change type (`feat`, `fix`, `chore`, `docs`, …), `security-debt`,
  `tech-debt`, `requirement-change`, and one `area:<module>` per module in Architecture. Reuse what exists
  and create only what was agreed.
- **Branches** — create the integration branch from `main` if missing, and push it.

Report the GitHub workflow settings the API cannot edit: "Item closed" → Done, and "Auto-archive items" with
filter `is:closed`. Add "Pull request linked to issue" → In Review only when `main` is the sole branch;
with an integration branch, PRs rarely auto-link closing keywords and `gh project item-edit` sets In Review
and Staging.

### Validate

Check that `gh project field-list` shows Status with its six options, `Sprint`, and `Estimate`, that
`gh label list` holds the agreed labels, and that the integration branch exists on the remote. No commit is
made for this area.

## 5. Area: `editor`

### Diagnose and ask

Inspect `.vscode/`, `.zed/`, any root `*.code-workspace`, `.gitignore`, and `docs/README.md` (`Editor`
section) against the stack, gates, drawing tool, active docs sites, and generated folders.

1. **Editors:** ask, word for word: "Editors: \<editors\> — writes \<folders\>. Confirm, or say what
   changes." `\<editors\>` is `VS Code`, `Zed`, or `VS Code and Zed`, matching `.vscode/`, `.zed/`, or
   `.vscode/ and .zed/` (default from existing folders, or both if neither exists). A correction replaces the
   set within those two; in evolution, a removed editor's folder goes under deletions.
2. **Extensions:** evaluate for a contributor cloning from scratch — never omit an extension because it is
   already installed locally:
   - **Include** when something stops working or goes unnoticed without it, or it corrects or guides while
     writing code: language servers, syntax/schema support for languages and config formats the editor lacks
     natively (e.g., Angular, Svelte, TOML, Kotlin, Swift), formatters, linters, framework IntelliSense
     (e.g., Tailwind), and `hediet.vscode-drawio` when the project uses draw.io.
   - **Exclude** looks (themes, icons), "may be useful" extras (e.g., GitHub Actions just because
     `.github/workflows/` exists), and built-in editor features.
   - **Settings vs. defaults:** each extension enters with its settings. When defaults serve (e.g., auto-finds
     its config file), it still enters recommendations with no redundant key in `settings.json`, and its row
     states which default serves and why.
   - **Conflicts:** an extension conflicting with a chosen one goes to `unwantedRecommendations` in VS Code.

Show the proposed table before writing — one row per extension (ID, what is missed without it, and its
settings or default and why), plus `unwantedRecommendations`. The adopter cuts what they want before
approving the change list.

In **evolution**, apply these same rules to every existing extension (including Zed IDs in `docs/README.md`),
setting, task, debug config, and `.code-workspace`, listing failures under deletions.

### Write

Write only at the repository root (never per-app `.vscode/` or `.zed/`), only for confirmed editors, and
never personal preferences (theme, font, keymap). Extensions read gate configs without copying their rules.
`.gitignore` ignores neither folder.

- **`.vscode/`:**
  - `extensions.json` — approved `recommendations` and `unwantedRecommendations`.
  - `settings.json` — verified settings per chosen extension: gate formatter on save; linter command/args
    matching gates (e.g., `rust-analyzer.check.command` = `clippy`); config paths when not auto-found; stack
    file associations; `search.exclude` and `files.watcherExclude` for generated folders (omit
    `files.exclude` so they stay inspectable in Explorer). Write an extension's own config file only when it
    needs one and no gate has one.
  - `tasks.json` — active docs site tasks (`docs: serve`, `docs: serve client`, from `{{skill:project-docs}}`)
    always; run, test, and check tasks only where VS Code does not list project commands itself (omit for
    `package.json` scripts; include for Gradle-only and similar).
  - `launch.json` — only when F5 debugging fails without it.
  - `<repo>.code-workspace` (at repo root) — each app as a root folder, only in a monorepo where a language
    cannot load an app from the repo root.
- **`.zed/`:**
  - `settings.json` — `lsp.<server>` command/args matching gates; `languages.<Language>` formatter with
    `format_on_save: "on"`; `file_types`; `file_scan_exclusions` for generated folders.
  - `tasks.json` — JSON array of `{ "label", "command" }` under the same task rule (Zed also lists
    `package.json` scripts itself).
  - `debug.json` — only when default debugging fails without config and either Zed is the sole editor or
    `.vscode/launch.json` does not cover Zed's adapter; otherwise rely on Zed's `.vscode/launch.json`
    fallback (and create `.zed/debug.json` in evolution if `.vscode/` is removed).
  - List Zed extension IDs passing the inclusion rule in `docs/README.md` under `Editor` (Zed reads
    `auto_install_extensions` only globally and has no project-level `unwantedRecommendations` or
    `.code-workspace`; Zed previews diagrams, edited in draw.io desktop or VS Code), in this area's change
    list and commit.

### Validate

- Every JSON file parses cleanly, and `.gitignore` ignores neither `.vscode/` nor `.zed/`.
- **Manifests:** verify every setting in `.vscode/settings.json` exists in its extension's `package.json`
  (`contributes.configuration`) — local install first, then upstream `package.json` (source repo, Open VSX,
  or Marketplace). Never keep an unverified setting: remove it from `settings.json` and list it in `Open`.
  For Zed, verify keys against Zed's supported settings and the LSP server's schema.
- **Format on save:** confirm the configured formatter invokes the exact tool and config file of the format
  gate with no conflicting editor keys, and run the format gate command. Pause for the adopter to save a file
  and confirm an empty diff only when parity cannot be proven from config alone.
- **Tasks:** run every command in `tasks.json` and confirm it succeeds (for background docs servers, start,
  verify it serves without error, and stop it), matching active docs sites or commands the editor does not
  list itself.

## 6. Area: `docs`

Load `{{skill:project-docs}}` and `{{skill:diagrams}}` with {{capability:skill-tool}} before diagnosing or
writing.

### Diagnose

Check `docs/` (and `client-docs/` if present) against `{{skill:project-docs}}`:

- Previous layouts (`previous-layouts.md`): `docs/work/`, `client-docs/`, `docs/architecture/`,
  `docs/data-model/`, `docs/requirements/`, `docs/design/`, `docs/roadmap/`, or `process-*` / `use-cases-*`
  in `requirements/diagrams/`.
- Folder names (`folder-names.md`): whether non-English docs carry `folders` in `docs/README.md` front matter
  and the matching pointer in root `AGENTS.md` under **Language**.
- Readers and content: whether confirmed readers' docs exist, match code and ADRs, and pass
  `tightship docs check`.
- Drawing tool: whether root `AGENTS.md` records the project's drawing tool under **Conventions**.

### Ask

Ask only what is new or contradicted, one decision at a time:

1. **Documents per reader:** propose documents from `{{skill:project-docs}}`'s **Documents per reader** table
   for all four readers by default (in evolution, keep any reader previously excluded in `docs/README.md`
   unless changed). Include the "Always" column whole, and include an optional document only when its case
   exists in this project, stating its reason next to it (for example, omit component, class, state, Chen,
   and crow's foot diagrams on a single-block project with no database). Ask word for word: "Docs for:
   \<readers\> — writes \<documents\>. Confirm, or say what changes."
2. **Presentation language:** when presentation docs are in the confirmed list, ask word for word:
   "Presentation docs in \<language\>. Confirm, or say what changes.", starting from the repo's docs
   language.
3. **Drawing tool:** ask word for word: "Diagrams: draw.io\<exceptions\>. Confirm, or say what changes.",
   where `\<exceptions\>` is empty or `, with \<types\> in Mermaid`. Offer Mermaid for sequence, state,
   class, and crow's foot. Another tool the adopter names is used, and no file for it in `{{skill:diagrams}}`
   is required.
4. **Design tool:** when the project has an interface and no design tool is settled yet, ask which tool the
   team uses to document screens.
5. **Folder names:** when the docs' language is not English, propose names by `folder-names.md` (using its
   Portuguese table for Portuguese, or proposing names to confirm for any other language; tool-fixed names
   like `README.md` and `CHANGELOG.md` and market English terms stay in English, without accents).

### Change list and migration

Include every created, moved, renamed, or edited path in the change list, listing removed readers' folders
and deleted files apart. Include the root `AGENTS.md` lines below in the same change list.

When docs follow a previous layout, read `{{skill:project-docs}}`'s `previous-layouts.md` and plan the move
by its table — including `docs/work/roadmap/` → `docs/product/roadmap/`, `docs/work/specs/` → `docs/specs/`,
`client-docs/` → `docs/presentation/` (`tutorial.md`, `guides/`, and `reference/environments.md` into
`manual/`, `reference/features.md` as `features.md`), `process-<name>` diagrams into
`docs/product/processes/diagrams/`, and `use-cases-<area>` diagrams replaced by
`docs/product/requirements/permissions.md` with the old diagrams listed for deletion. Apply target-language
folder and file names in the same move. State in the change list **every folder moved, every file renamed or
listed for deletion, and the number of links rewritten**. Move nothing until approved.

### Write

- Write or realign the confirmed docs by `{{skill:project-docs}}` (structure, per-folder sections, and local
  docs site) from requirements, ADRs, and — in detection — code. Split any single-file doc
  (`docs/requirements.md`, `docs/architecture.md`, …) into its folder, preserving content and updating links.
  Load `{{skill:database-design}}` with {{capability:skill-tool}} for `system/data-model/`.
- Draw every diagram with `{{skill:diagrams}}`, using each type's confirmed tool.
- Record the drawing tool answer in root `AGENTS.md` under **Conventions** (a diagram type always uses its
  recorded tool). When docs are not in English, write `folders` in `docs/README.md` front matter and add a
  line in root `AGENTS.md` under **Language** stating that the docs' folder names are in `docs/README.md`.
- Write presentation docs (`docs/presentation/` and `zensical.client.toml`) by `presentation.md` in the
  confirmed presentation language, with `client-site/` in `.gitignore`. Put `site/` in `.gitignore` for the
  internal site.
- When a reader or group is excluded, drop its folders and state why in `docs/README.md`. With presentation
  docs only, `docs/` keeps what other commands write (requirements, roadmap, specs, decisions) and omits
  `system/`, `product/design/`, and the internal site.
- In evolution, realign docs with what changed and fix any doc that contradicts code or an ADR.

### Validate

- `tightship docs check` exits 0.
- Every `.drawio.svg` carries its diagram (`grep -c mxfile <file>` is not 0).
- `zensical build` exits 0 for the internal site (when present), and the served site passes the crawl and
  both-themes checks in `{{skill:project-docs}}`.
- With presentation docs, `zensical build -f zensical.client.toml` exits 0 and passes the checks in
  `presentation.md`.

## Output

Report the path and only the areas that ran:

```text
Bootstrap:
- Path:     [evolution / detection / decision — reason]
- Areas:    [each area run · commit hash or no repo files · validation ok]
- Contract: [paths written/changed · ≤ 4,000 chars]
- Skills:   [project skills written · each gate with exit code]
- Project:  [url · Status ok · Sprint <length> · Estimate · labels created/reused · workflows for you to set]
- Editor:   [editors · .vscode/, .zed/, and .code-workspace files written or removed · extensions removed]
- Docs:     [readers · folder map or English · drawing tool · sites checked · presentation language]
- Open:     [what is declared pending / none]
```
