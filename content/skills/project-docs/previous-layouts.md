# Moving docs from a previous layout

The bootstrap moves docs written on an earlier structure by this table and rewrites every link that pointed
into a moved folder. `docs/decisions/` and `docs/guides/` stay.

| First layout | Second layout | Current |
| --- | --- | --- |
| `docs/requirements/` | `docs/product/requirements/` | `docs/product/requirements/` |
| `docs/design/` | `docs/product/design/` | `docs/product/design/` |
| `docs/architecture/` | `docs/system/architecture/` | `docs/system/architecture/` |
| `docs/data-model/` | `docs/system/data-model/` | `docs/system/data-model/` |
| `docs/roadmap/` | `docs/work/roadmap/` | `docs/product/roadmap/` |
| `docs/specs/` | `docs/work/specs/` | `docs/specs/` |
| `docs/stylesheets/`, `docs/javascripts/` | `docs/assets/stylesheets/`, `docs/assets/javascripts/` | the same as the second |
| any other folder of pages a user follows, such as `docs/install/` | `docs/guides/<folder>/` | `docs/guides/<folder>/` |
| — | `client-docs/README.md` | `docs/presentation/README.md` |
| — | `client-docs/tutorial.md` | `docs/presentation/manual/getting-started.md` |
| — | `client-docs/guides/` | `docs/presentation/manual/` |
| — | `client-docs/reference/features.md` | `docs/presentation/features.md` |
| — | `client-docs/reference/environments.md` | `docs/presentation/manual/environments.md` |
| — | `client-docs/assets/` | `docs/presentation/assets/` |
| `process-<name>` in `docs/requirements/diagrams/` | `process-<name>` in `docs/product/requirements/diagrams/` | `docs/product/processes/diagrams/` |
| `use-cases-<area>` in `docs/requirements/diagrams/` | `use-cases-<area>` in `docs/product/requirements/diagrams/` | a table in `docs/product/requirements/permissions.md`; the diagram is listed for deletion |

- `docs/work/README.md` has no place in the current structure: what it says goes to `docs/README.md`.
- Names follow the language of the docs in the same move, by [`folder-names.md`](folder-names.md).
- The change list holds every folder moved, every file renamed or listed for deletion, and the number of links
  rewritten.
- After the move, `tightship docs check` exits 0.
