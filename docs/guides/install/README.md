# Where tightship runs

English · [Português](README.pt-BR.md)

Where tightship runs: one row per surface of each harness on your machine, with how the plugin gets there
and which of its pieces load. A piece that does not load says why.

| Harness | Surface | How it gets there | Contract | Skills | Commands | Hooks | Status line | Vault |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Claude Code | CLI¹ | The installer, or `claude plugin install` | Yes | Yes | Yes | Yes | Yes | Yes |
| Claude Code | Desktop app | The same install as the CLI: the app's local sessions read `~/.claude` | Yes | Yes | Yes | Yes | No⁴ | Yes |
| Claude Code | Zed's terminal¹ | The same install as the CLI | Yes | Yes | Yes | Yes | Yes | Yes |
| Claude Code | Zed's agent panel | The `claude-acp` registry entry | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) |
| Cursor | Editor | The installer, or a copy into `~/.cursor/plugins/local/` | Yes | Yes | Yes | Yes | No⁵ | Yes |
| Cursor | `agent` CLI² | The same install as the editor | Yes | Yes | Yes | Yes | Yes | Yes |
| Cursor | Zed's terminal² | The same install as the editor | Yes | Yes | Yes | Yes | Yes | Yes |
| Cursor | Zed's agent panel | The `cursor` registry entry | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) |
| Antigravity | CLI³ | The installer, or `agy plugin install` | Yes | Yes | Yes | Yes | Yes | Yes |
| Antigravity | IDE | The same install as the CLI: the IDE reads `~/.gemini/config/plugins/` | Yes | Yes | Yes | Yes | No⁶ | Yes |
| Antigravity | Desktop app | The same install as the CLI: the app reads `~/.gemini/config/plugins/` | Yes | Yes | Yes | Yes | No⁶ | Yes |
| Antigravity | Zed's terminal³ | The same install as the CLI | Yes | Yes | Yes | Yes | Yes | Yes |
| Antigravity | Zed's agent panel | The `antigravity-acp` registry entry | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) | [Not checked yet](https://github.com/ATNexusLab/tightship/issues/163) |

On a CLI row, a `Yes` comes from the unit and integration tests, which run the CLI. Zed's terminal runs the
same CLI, so its row repeats the CLI's. No test runs a desktop app, an IDE, or Zed's agent panel: a `Yes`
there comes from a session in use, and a cell not checked yet links the issue that tracks it.

1. Claude Code: `crates/xtask/tests/contract.rs` builds the contract and its hooks and runs them;
   `crates/xtask/tests/build/references.rs` builds the skills and commands;
   `crates/xtask/tests/install/claude_code.rs` installs the plugin, applies the status line, and creates
   the vault.
2. Cursor: `crates/xtask/tests/cursor_contract.rs` checks the hooks and runs the contract;
   `crates/xtask/tests/build/cursor.rs` builds the skills, commands, and status line hook;
   `crates/xtask/tests/install/cursor.rs` installs into `~/.cursor/plugins/local/`;
   `crates/tightship/tests/hook/start.rs` reads the vault. No test runs the vault's hooks from the built
   plugin.
3. Antigravity: `crates/xtask/tests/antigravity_cli_contract.rs` runs the contract hooks;
   `crates/xtask/tests/build/manifest.rs` builds the skills and commands;
   `crates/xtask/tests/install/antigravity_cli.rs` installs and writes the status line;
   `crates/tightship/tests/hook/contract_part.rs` injects the vault's notes. No test renders the status
   line from Antigravity's settings folder.
4. Claude Code's desktop app draws no status line: its Code tab replaces the terminal.
5. Cursor's editor has no status line: only the `agent` CLI reads `statusLine` in `~/.cursor/cli-config.json`.
6. Antigravity documents `statusLine` [for the CLI only](https://antigravity.google/docs/settings); the IDE
   and the app draw none.

Web surfaces are not supported: claude.ai, claude.ai/code, Cursor's Cloud Agents, and Antigravity's Remote
Agents. tightship works on a checkout on your machine.

## Codex

The [Codex installer](codex/README.md) registers the local marketplace and the user hooks. The
CLI results use Codex CLI **0.174.0**. Desktop rows are for local Codex sessions.

| Surface | Install | Contract | Skills | Commands | Hooks | Vault | CLI footer | Terminal title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CLI on macOS | Installer | Observed | Observed | Observed | Observed | Observed | Observed | Observed¹ |
| CLI on Linux | Installer observed² | Observed² | Handoff observed² | Handoff observed² | Startup observed² | Observed² | Configured² | Configured² |
| CLI on native Windows | PowerShell installer | Pending² | Pending² | Pending² | Pending² | Pending² | Pending² | Pending² |
| Desktop app on macOS | Local Codex install pending verification | Pending³ | Pending³ | Pending³ | Pending³ | Pending³ | N/A⁴ | N/A⁴ |
| Desktop app on Windows | Local Codex install pending verification | Pending³ | Pending³ | Pending³ | Pending³ | Pending³ | N/A⁴ | N/A⁴ |
| IDE extension | Native plugins unavailable⁵ | Unavailable⁵ | Unavailable⁵ | Unavailable⁵ | Unavailable⁵ | Unavailable⁵ | N/A⁴ | N/A⁴ |

1. The macOS CLI showed the project and activity spinner. Task-progress rendering still needs a
   session that exposes the plan tool. With two allowance windows at 80 columns, the footer fit on
   one line. At 60 columns, the model label wrapped and both allowances remained readable.
   [Codex qualification evidence](https://github.com/ATNexusLab/tightship/blob/develop/harnesses/codex/probe/evidence.md)
2. A Debian arm64 container verified Linux install and removal, both native settings, and a CLI
   session using a loopback recorder. The session delivered the contract, map, and pinned vault
   note index and resolved the handoff command skill with its argument. The other commands,
   compaction, and both displays still need candidate checks. Windows needs a native host for
   its candidate checks. Verify isolation directly in production on both platforms.
3. Qualification needs a desktop build and a live local session on each OS. Record the build
   separately from the CLI version.
4. Tightship sets two terminal UI keys in the Codex CLI. The app and extension do not present
   that CLI footer or terminal title.
5. OpenAI documents that the IDE extension does not support plugins. The cells cover the
   Tightship package, including its installed hooks and vault integration.
   [Codex plugin availability](https://learn.chatgpt.com/docs/plugins#use-plugins-from-a-supported-surface)

## Windows and Smart App Control

Smart App Control in Windows 11 blocks unsigned programs, and `tightship.exe` is not signed yet. While it
blocks the binary, the hooks and the status line do nothing: since 1.4.1 they end quietly, where 1.4.0
showed `SessionStart:startup hook failed` at every session. To run tightship, turn Smart App Control off in
Windows Security → App & browser control → Smart App Control settings.

Releases will be signed once SignPath approves the project, with SignPath Foundation as the publisher; the
[code signing policy](https://github.com/ATNexusLab/tightship#code-signing-policy) says how they are
signed. To check a release, run `Get-AuthenticodeSignature` on `bin\windows-x64\tightship.exe` in the
plugin folder: a signed binary reports `Valid`. Smart App Control can still block a newly signed binary
until it builds reputation, and a release whose signing failed says so in its notes. `tightship update`
cannot bring a release to a machine that blocks the binary, since it runs that binary: update through the
harness's plugin update or the installer.

Install guides: [Claude Code](claude-code/README.md) · [Cursor](cursor/README.md) ·
[Antigravity CLI](antigravity-cli/README.md) · [Codex](codex/README.md).
