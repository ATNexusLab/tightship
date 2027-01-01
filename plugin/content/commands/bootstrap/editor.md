# The editor area

## Diagnose and ask

Inspect `.vscode/`, `.zed/`, any root `*.code-workspace`, `.gitignore`, and `docs/README.md` (`Editor`
section) against the stack, gates, drawing tool, active docs sites, and generated folders.

1. **Editors:** when `{{skill:grilling}}` calls for it, or no editor folder exists, ask, word for
   word: "Editors: \<editors\> — writes \<folders\>. Confirm, or say what changes." `\<editors\>` is
   `VS Code`, `Zed`, or `VS Code and Zed`, matching `.vscode/`, `.zed/`, or `.vscode/ and .zed/` (default
   from existing folders, or both if neither exists). A correction replaces the set within those two; in
   evolution, a removed editor's folder goes under deletions.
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

## Write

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

## Validate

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
