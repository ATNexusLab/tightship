---
covers:
  - crates/tightship/**
---

# tightship binary

**Lives in:** `crates/tightship/` · **Technology:** Rust · **Milestone:** M1, from epic #5; epic #6 adds the handoff;
M3, epic #59 adds `options.toml` and `injectSteps` output

The one program the plugin ships, with a subcommand per function. Epic #5 builds the first two:

| Subcommand | Run by | Does |
| --- | --- | --- |
| `tightship hook start\|export\|checkpoint` | The plugin's hooks | Puts the [memory](../concepts/memory.md) context and the checkpoint in the session, and exports the vault's folder to it; `hook prompt` is gone since M3 (#118) |
| `tightship vault path\|init\|search\|new\|lint\|sync` | The agent, through its shell | Reads, writes, lints, and syncs the adopter's vault, and creates one from the template; the sync also expires notes and keeps the rules block (M3, #118); `new` stops on a title alike, and a full lint records its date (#193) |
| `tightship vault handoff release\|claim` | The agent, through the command `handoff` (M1, #6) | Writes the project's handoff, or removes it and prints what it removed; never runs git |
| `tightship hook status-line` | The plugin's hook, at `startup` | Writes the [status line](../concepts/status-line.md) into the user settings while its option is on, follows the plugin's folder, or puts the previous one back (M1, #7; #55) |
| `tightship status-line render` | Claude Code, Cursor's CLI, and Antigravity CLI, as the status line | Prints the baseline's two rows for the session's JSON (M1, #7; M2, #58; M3, #59) |
| `tightship hook contract-part <file>` | The plugin's hooks in Cursor (M2, #58) and Antigravity CLI (#89) | Prints one packed contract part from `${TIGHTSHIP_ROOT}/contract/` unless its option is `false` |
| `tightship hook update` | The session-start hook in Cursor and Antigravity CLI | Prints the pending update notice once, and starts `tightship update` as a detached process when the last check is more than a day old |
| `tightship update` | That hook, or the adopter | Downloads the latest release when it is newer, checks its sha256, and swaps the plugin's files in place, rolling back on failure. In Claude Code, which updates the plugin itself, prints the commands that do it (#232) |
| `tightship hook map` | The adopter or agent, on demand | Lists relative paths from the working folder as plain text, up to 2,000 characters; a longer list folds its deepest folders into one line each with their file count, and a truncation notice comes only when the top folders alone do not fit |
| `tightship hook clean` | The session-start hook at `startup`, and the installer | Removes every leftover `clean.json` lists that still exists, and every older version folder of the plugin no session uses (#140) |
| `tightship hook marketplace-auto-update` | Claude Code's hook, at `startup` | Writes `autoUpdate` on the plugin's entry in `extraKnownMarketplaces`, following the `auto_update` option |
| `tightship options set\|list\|reset\|disabled` | The adopter | Edits `${TIGHTSHIP_DATA}/options.json`; `disabled` exits 0 when the option is `false`, and rejects `vault_folder`, which is no on/off option (#99) |
| `tightship docs check\|affected\|export` | The agent, through the commands `closeout`, `sprint close`, and `share`; CI | `check` reports where `docs/` drifted from the code and exits 1 on a finding; `affected` names the docs whose `covers` match the files a diff changes (M4, #160); `export` turns presentation Markdown into PDF (with optional per-page PNG previews), Word (`.docx`), or slides (`.pptx`), with optional organization templates (M5, #206) |
| `tightship verifier` | The Codex skill `$tightship:adversarial-verifier` | Reads one claim from stdin and returns a structured verdict from an independent, ephemeral session (M4, #182) |

The docs check reads the repository's own names for the docs folders from `folders` in `docs/README.md`, and
keeps the presentation docs from linking into the rest (M5, #203,
[ADR 0006](../../../decisions/0006-docs-are-laid-out-by-reader.md)).

The binary reads `TIGHTSHIP_*` variables, which the hook lines or the launcher of each harness set from
that harness's own, and falls back to `${TIGHTSHIP_DATA}/options.toml` when an option variable is unset
(M3, #59), or to no file at all when `TIGHTSHIP_DATA` is unset (#90), so it names no harness, plus
`COLUMNS`, the terminal's width, for the status line (M1, #7). When `TIGHTSHIP_HOOK_OUTPUT` names a JSON
file, non-empty hook output fills that file's `"{text}"` slot, and the binary prints the filled JSON; the
harness folder ships that file (M3, #59). The memory checkpoint takes its shape from
`TIGHTSHIP_CHECKPOINT_OUTPUT` when it is set. `hook start` reads the project's folder at the JSON pointer
`TIGHTSHIP_PROJECT_POINTER` names in the hook's input, when it is set. `update` reads the plugin's name,
version, and repository from the manifest `TIGHTSHIP_MANIFEST` names, and picks its archive by
`TIGHTSHIP_HARNESS`; when `TIGHTSHIP_UPDATE_GUIDE` names a text file, it prints that file and does nothing
else. `TIGHTSHIP_STATUS_LINE_COMMAND` replaces the status line command the binary writes
into the settings, and `status-line render` strips `TIGHTSHIP_MODEL_PREFIX` from the model's name (#78).
`cargo xtask build` fails when a harness's neutrality term appears in `crates/tightship/src/`.

`bin/tightship` is a `sh` launcher (and `bin/tightship.cmd` is a Windows batch launcher that PowerShell, cmd,
and hooks under `cmd /c` find, M3, #59, #116) that runs `bin/<platform>/tightship` for the machine, among
`macos`,
`linux-x64`, `linux-arm64`, and `windows-x64`. The plugin's `bin/` is on the `PATH` of the agent's shell tool,
so a piece calls `tightship` by name. Until epic #8, `cargo xtask build` compiles only the platform of the
machine that builds. From epic #8, Windows on arm64 runs the `windows-x64` binary emulated, the hooks and the
status line run the launcher through `sh`, and the launcher restores the executable bit of the binary and its
own when an install dropped it. On Windows, a binary that fails and then cannot print its usage either was
blocked by Windows, as Smart App Control blocks an unsigned one: both launchers then print where to read
about it on stderr and exit 0, so a hook does not fail at every session. A signed release keeps that path,
since Smart App Control can block a newly signed binary until it builds reputation (#176).

In `crates/tightship/src/`, `main.rs` calls the CLI, which parses arguments, dispatches commands, and
maps their results to exit codes. The command declarations generate help for each level of the CLI.
For example, `tightship vault new --help` shows the flags for creating a note. An invocation error
prints the Tightship diagnostic and the root help on stderr, then exits with code 1.
Each domain exposes its operations through its `mod.rs` and
owns the errors those operations produce. `install/setup/` handles installation and rollback,
and `install/lifecycle/` tracks sessions and activates pending releases. In `vault/`, note storage,
session context, and maintenance have their own modules. `system/` holds shared environment,
file, and Git operations
([ADR 0002](../../../decisions/0002-tightship-binary-modules-and-dependencies.md)). `update/` downloads,
hashes, and extracts through `curl`, `sha256sum` or `shasum`, and `unzip` on macOS and Linux, and through
`powershell` on Windows, run as processes the way `git` is
([ADR 0003](../../../decisions/0003-the-plugin-updates-itself-from-github-releases.md)).

The binary delegates network access to Git for `vault sync`, to the release tools for `update`, and to
Codex for an explicit verifier session. The verifier's separate MCP shell has networking disabled
and can write only in the private copy. The binary writes where [security](../concepts/security.md)
lists. Command failures leave the session running
([NFR-REL-01](../../../product/requirements/non-functional/reliability.md#nfr-rel-01)).

**To change it safely:** the original rules, messages, and exit codes are in the specs of
[epic #5](../../../specs/memory/keep-the-vault.md), [epic #6](../../../specs/handoff/hand-off-the-session.md),
[epic #7](../../../specs/status-line/show-the-status-line.md),
[epic #59](../../../specs/antigravity-cli-plugin/antigravity-cli-plugin.md), and
[auto-update](../../../specs/auto-update/update-the-plugin.md), and the tests in `crates/tightship/` lock them.
