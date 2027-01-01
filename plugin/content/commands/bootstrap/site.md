# The site area

The structure of `docs/` and the local site that serves it; `{{command:requirements}}` and `{{command:docs}}`
write what goes in it. Load `{{skill:project-docs}}` and `{{skill:diagrams}}` with {{capability:skill-tool}}
before diagnosing or writing.

## Diagnose

Check `docs/` (and `client-docs/` if present) against `{{skill:project-docs}}`:

- Previous layouts (`previous-layouts.md`): `docs/work/`, `client-docs/`, `docs/architecture/`,
  `docs/data-model/`, `docs/requirements/`, `docs/design/`, `docs/roadmap/`, or `process-*` / `use-cases-*`
  in `requirements/diagrams/`.
- Folder names (`folder-names.md`): whether non-English docs carry `folders` in `docs/README.md` front matter
  and the matching pointer in root `AGENTS.md` under **Language**. On a new project, `{{command:requirements}}`
  may have written them already.
- The site: `docs/README.md` as the home page, `zensical.toml`, the stylesheets and scripts under
  `docs/assets/`, and `site/` in `.gitignore`, by `site.md` in `{{skill:project-docs}}`.
- Drawing tool: whether root `AGENTS.md` records the project's drawing tool under **Conventions**.

## Ask

One decision at a time, confirming what is already recorded only when `{{skill:grilling}}` calls for it:

1. **Folder names:** when the docs' language is not English and `docs/README.md` has no `folders`, propose
   names by `folder-names.md` (its Portuguese table for Portuguese, or names to confirm for any other
   language; tool-fixed names like `README.md` and `CHANGELOG.md` and the market's English terms stay in
   English, without accents).
2. **Drawing tool:** ask word for word: "Diagrams: draw.io\<exceptions\>. Confirm, or say what changes.",
   where `\<exceptions\>` is empty or `, with \<types\> in Mermaid`. Offer Mermaid for sequence, state,
   class, and crow's foot. Another tool the adopter names is used, and no file for it in `{{skill:diagrams}}`
   is required.

## Change list and migration

Include every created, moved, renamed, or edited path in the change list, deleted files listed apart, and
the root `AGENTS.md` lines below.

When docs follow a previous layout, read `{{skill:project-docs}}`'s `previous-layouts.md` and plan the move
by its table — including `docs/work/roadmap/` → `docs/product/roadmap/`, `docs/work/specs/` → `docs/specs/`,
`client-docs/` → `docs/presentation/` (`tutorial.md`, `guides/`, and `reference/environments.md` into
`manual/`, `reference/features.md` as `features.md`), `process-<name>` diagrams into
`docs/product/processes/diagrams/`, and `use-cases-<area>` diagrams replaced by
`docs/product/requirements/permissions.md` with the old diagrams listed for deletion. Apply target-language
folder and file names in the same move. State in the change list **every folder moved, every file renamed or
listed for deletion, and the number of links rewritten**. Move nothing until approved. A moved doc that no
longer matches the code is left for `{{command:docs}}`, named in the output.

## Write

- `docs/README.md` as the home page by `{{skill:project-docs}}`: the map of the documentation and how to open
  the local site, with `folders` in its front matter when the docs are not in English.
- The local site by `site.md` in `{{skill:project-docs}}`: `zensical.toml`, the stylesheets and
  scripts copied to `docs/assets/`, and `site/` in `.gitignore`. The theme takes the values of
  `product/design/tokens.md` when it exists, and the Zensical defaults otherwise.
- The drawing tool in root `AGENTS.md` under **Conventions** (a diagram type always uses its recorded tool),
  and, when the docs are not in English, a line under **Language** stating that the docs' folder names are in
  `docs/README.md`.

## Validate

- `tightship docs check` exits 0.
- `zensical build` exits 0, and the served site passes the crawl and both-themes checks in
  `site.md` of `{{skill:project-docs}}`.
