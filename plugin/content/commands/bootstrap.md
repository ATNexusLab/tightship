+++
name = "bootstrap"
description = "Set up a repository for the workflow, or update one area at a time: contract, skills, project, docs site, and editor"
argument-hint = "[contract|skills|project|site|editor | optional notes]"
invocation = "user"
+++

Set up the repository for the workflow, layered on top of the global contract, for: {{capability:arguments}}

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: with no SRS,
`{{command:requirements}}`; otherwise `{{command:docs}}`. The next step is named, never started: no
command runs the next one by itself.

This command manages five areas, each created on first run and updated alone on later runs:

1. **`contract`** — the repo's `AGENTS.md` files: one at the root, plus one per area (`apps/<app>/`, a
   monorepo workspace) with its own stack or conventions — {{capability:area-instructions}}. Area files keep
   the root's sections, scoped to the area, and never repeat or contradict the root.
2. **`skills`** — project skills in {{capability:project-skills-folder}}: `gates` and one skill per procedure
   of an area or step.
3. **`project`** — the project host (`GitHub`, `GitLab Free`, or `GitLab Premium`), its board, sprint setup,
   labels, and integration branch.
4. **`site`** — the structure of `docs/` and its local docs site: `docs/README.md` with its folder map, the
   site's config and theme, and the drawing tool. The content of the docs is `{{command:docs}}`'s.
5. **`editor`** — `.vscode/` for VS Code, `.zed/` for Zed, or both.

If {{capability:arguments}} is one of those five area names, target only that area; any other text is a note
about the project. This command does not move code, open an ADR, or write the content of the docs
(`{{command:spec}}` owns ADRs, `{{command:sprint}}` the roadmap and sprints, `{{command:requirements}}` the
SRS, and `{{command:docs}}` the docs that describe what exists).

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
| site | outdated | client-docs/ moves to docs/presentation/; docs/work/ is dissolved |
| editor | up to date | — |
```

- **Area argument given:** compare only that area, show its state and what changes, and skip questions
  belonging to other areas (for example, ask nothing about stack, branches, or language when running
  `editor`).

Run the selected areas — or all five on a first run (`detection` or `decision`) — in order: `contract` →
`skills` → `project` → `site` → `editor`, since the editor's tasks serve the site. Complete each area
through all five steps before starting the next:

1. **Ask** — load `{{skill:grilling}}` with {{capability:skill-tool}} and ask this area's
   decisions, one at a time. It says which facts of the repository to confirm. Any decision the adopter
   leaves open goes to `Open` and is never filled in.
2. **Approve** — show that area's change list before writing or mutating anything, with files or folders to
   delete listed apart from additions and edits. Wait for approval.
3. **Apply** — write or update the area's files, including any narrow pointer line that area owns in root
   `AGENTS.md` or `docs/README.md` (already named in its change list).
4. **Validate** — run that area's checks. Fix every failure before going on; never commit red.
5. **Offer the commit** — show the area's diff and ask whether to commit it and go on. On a yes, commit that
   area alone in one Conventional Commit in the repository's commit language (pass the commit message through
   `{{skill:prose-editing}}`, loaded with {{capability:skill-tool}}). When the user says to commit straight
   through, commit each area without asking again. `project` asks to commit only when it writes or updates
   the `Project host:` line in root `AGENTS.md`.

## 2. The areas

Each area's steps are in a part of their own. Before diagnosing an area, read its part, and none of an area
this run leaves out:

| Area | Part |
| --- | --- |
| `contract` | [`contract.md`](bootstrap/contract.md) |
| `skills` | [`skills.md`](bootstrap/skills.md) |
| `project` | [`project.md`](bootstrap/project.md) |
| `site` | [`site.md`](bootstrap/site.md) |
| `editor` | [`editor.md`](bootstrap/editor.md) |

## Output

Report the path and only the areas that ran:

```text
Bootstrap:
- Path:     [evolution / detection / decision — reason]
- Areas:    [each area run · commit hash, left in the diff, or no repo files · validation ok]
- Contract: [paths written/changed · ≤ 4,000 chars]
- Skills:   [project skills written · each gate with exit code]
- Project:  [host & scenario · url · board/sprint/estimate ok · labels created/reused · UI settings to check]
- Site:     [folder map or English · drawing tool · layout moved · site checked]
- Editor:   [editors · .vscode/, .zed/, and .code-workspace files written or removed · extensions removed]
- Open:     [what is declared pending / none]
- Next:     [<command or skill> — why]
```
