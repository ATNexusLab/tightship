---
covers:
  - plugin/content/options.toml
  - crates/tightship/src/options/**
  - crates/xtask/src/build/harnesses/**
---

# Options

**Milestone:** M1, epic #3; M2, epic #58; M3, epic #59; M4, epic #142

The contract, the memory layer, the status line, auto-update, and subscription billing are options the
adopter turns on or off ([FR-INS-03](../../../product/requirements/functional/install.md#fr-ins-03)).
`plugin/content/options.toml` lists them, and each harness stores the adopter's choices:

- **Claude Code** (M1, #3): the manifest's `userConfig`. Claude Code asks for each option, stores it in the
  adopter's user settings, keeps it across an update, and deletes it on uninstall.
- **Cursor** (M2, #58): `$HOME/.cursor/tightship/options.json`, written by the installer or `tightship options`.
- **Antigravity CLI** (M3, #59): `${PLUGIN_DATA}/options.toml`
  (`~/.gemini/config/plugin_data/tightship/options.toml`), written by `install.sh` / `install.ps1` or by the
  adopter and preserved across plugin updates by Antigravity CLI.
- **Codex** (M4, #142): `${CODEX_HOME}/tightship/options.toml` (`~/.codex/tightship/options.toml` by
  default), written by the installer or edited directly and preserved across updates.

`auto_update` decides whether each release installs by itself. Cursor and Antigravity CLI read it before
`tightship update` downloads anything; Claude Code passes it to `tightship hook marketplace-auto-update`, which
turns the harness's own marketplace auto-update on or off
([auto-update spec](../../../specs/auto-update/update-the-plugin.md)).

`subscription_billing` gates the contract's Billing part, as `memory` gates its Memory part. On, a
subagent's cost estimate shows tokens; off, for API billing, the contract adds their cost in dollars.

## Reading an option

An option is off only when its value is exactly `false`. An absent value, or any other, is on, because an
option the adopter never set reaches no piece
([FR-INS-03.2](../../../product/requirements/functional/install.md#fr-ins-03)).

| Where | Reads | Never set |
| --- | --- | --- |
| A hook in Claude Code | `CLAUDE_PLUGIN_OPTION_<NAME>`, `<NAME>` uppercased | Absent, so on |
| A hook or `tightship` in Antigravity CLI (M3, #59) | `${TIGHTSHIP_DATA}/options.toml` when `TIGHTSHIP_<NAME>` is unset | Absent file or key, so on |
| A skill, a command, or an agent | The token `{{option:<name>}}`, rendered `${user_config.<name>}` in Claude Code (M1, #6) and `<name>` in Antigravity CLI (M3, #59) | Not `false`, so on |

## The vault folder

Next to the five boolean options, `plugin/content/options.toml` declares `vault_folder`, a setting of type
`directory` that belongs to the memory layer (M1, #5). Each entry names its `type`, `boolean` or
`directory`. A `boolean` renders with the default `true`; a `directory` renders with no default, so a
folder the adopter never set reaches `tightship` as an absent variable or key, and memory then has no
vault.

A change reaches the hooks from the next session start. Each option's epic reads it this way: the contract
in #4, whose [hooks](contract.md) are the first to read one, memory in #5 and #6, the status line in #7. The
handoff command (#6) is the first piece to read one, to say memory is off.

Every rule and error message: the [epic #3 spec](../../../specs/options/choose-the-options.md) and the
[epic #59 spec](../../../specs/antigravity-cli-plugin/antigravity-cli-plugin.md).
