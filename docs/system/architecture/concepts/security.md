---
covers:
  - crates/xtask/src/scan.rs
  - crates/xtask/src/scan/**
  - crates/tightship/src/update/**
  - plugin/content/options.toml
  - crates/tightship/src/hook/**
  - crates/tightship/src/verifier/**
  - crates/xtask/src/build/harnesses/**
  - plugin/harnesses/*/harness.toml
  - plugin/harnesses/codex/plugin/verifier.toml
---

# Security

The repository is public, and the plugin runs on machines that are not the maintainer's.

## What never ships

| What | Requirement | Held by |
| --- | --- | --- |
| The maintainer's name, email addresses, user names, and home paths | [NFR-SEC-01](../../../product/requirements/non-functional/security.md#nfr-sec-01) | The identity scan, the last step of `cargo xtask build`, over every file of `dist/` |
| Any secret, in any commit | [NFR-SEC-02](../../../product/requirements/non-functional/security.md#nfr-sec-02) | gitleaks 8.30.1 over the whole history, in `cargo xtask scan` |
| Any vault note | [NFR-SEC-02](../../../product/requirements/non-functional/security.md#nfr-sec-02) | `cargo xtask scan`, over every tracked file |

The identity scan reads its terms from git's configuration, the operating system, and `.identity-terms`, a
file git ignores. The terms never enter the repository, and an error names the file and line without
printing the term, so a CI log cannot leak it.

## What the plugin may reach

From [ADR 0001](../../../decisions/0001-rust-build-and-tokenized-canonical-content.md):

- **Network:** the git remote of the adopter's vault, when the vault is synced
  ([FR-MEM-11](../../../product/requirements/functional/memory.md#fr-mem-11), M1, #5), which also carries
  the handoff (M1, #6). A handoff claim runs `git fetch` in the project's repository, through the
  adopter's git. In Cursor and Antigravity CLI, while the `auto_update` option is on, the GitHub Releases
  of the plugin's repository, at most once a day, from a process the session-start hook starts
  ([FR-INS-10](../../../product/requirements/functional/install.md#fr-ins-10), [ADR
  0003](../../../decisions/0003-the-plugin-updates-itself-from-github-releases.md)). Only a release whose
  archive matches the sha256 it published, and whose version is greater, is put in place.
  An explicit Codex verifier dispatch uses the adopter's authenticated model session. The dedicated
  verifier shell has networking disabled.
- **Disk:** the adopter's vault, and the `statusLine` key of the harness's user settings, while the adopter
  has the status line option on ([FR-STL-02](../../../product/requirements/functional/status-line.md#fr-stl-02),
  [status line](status-line.md), M1, #7). In the harness's own places, the plugin also writes, in the plugin's
  data folder, `status-line.json` (M1, #7), `rate-limits.json` (#133), and
  `options.toml` where the harness has no `userConfig` (M3, #59), `update.json` and `update.lock`
  (M3, FR-INS-10), plus one `export` line per session in the
  session's environment file (M1, #5). The options' state is kept in the harness's user settings or in
  `options.toml` inside the plugin's data folder ([options](options.md), M1, #3; M3, #59). The user settings
  can hold secrets in their `env`, so a rewrite keeps the file's permissions, and the temporary file beside it
  is readable only by the adopter (M1, #7). A plugin from before #118 also left a `checkpoints/` folder there,
  which nothing reads since M3 (#118) and which `tightship hook clean` removes (#140). The self-update writes
  the plugin's own folder in Cursor and Antigravity CLI, and in Claude Code the `autoUpdate` of the plugin's
  entry in `extraKnownMarketplaces` of the user settings (M3, FR-INS-10).
  Each Codex verifier run owns temporary files for its configuration, verdict, and repository copy.
  Tightship checks the native sandbox before dispatch. Direct edits in the model session are refused,
  and shell writes are confined to the copy. Tightship removes the temporary files after the run.
- **Removal:** `tightship hook clean` removes only what the harness's `[clean]` data lists, every path under
  the home folder: the companion plugins tightship replaced, their catalogs, caches, data folders, the files
  they wrote, and their entries in the harness's JSON files, plus the older version folders of tightship that
  the harness marked as orphaned and no session uses (#140). An uninstall runs the harness's own CLI.

The build writes only to `dist/`.
