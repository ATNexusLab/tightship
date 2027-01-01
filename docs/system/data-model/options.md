---
covers:
  - plugin/content/options.toml
  - crates/tightship/src/options/**
  - crates/tightship/src/hook/**
  - crates/xtask/src/build/harnesses/**
  - plugin/harnesses/*/harness.toml
---

# Options

**Milestone:** M1, epic #3; M3, epic #59 · **Specs:** [choose the options](../../specs/options/choose-the-options.md),
[Antigravity CLI plugin](../../specs/antigravity-cli-plugin/antigravity-cli-plugin.md)

The [Option](README.md#conceptual-model) entity as each harness stores it.

## Claude Code

One value per option, and the memory layer's vault folder (M1, #5), under the plugin's identifier in the
adopter's user settings:

```json
{
  "pluginConfigs": {
    "tightship@tightship": { "options": { "contract": true, "memory": true, "vault_folder": "/home/adopter/vault" } }
  }
}
```

| Attribute | Type | Domain | Written by |
| --- | --- | --- | --- |
| Name | key | `contract`, `memory`, `status_line`, `auto_update`, `subscription_billing`, from `plugin/content/options.toml` | The maintainer, in the manifest |
| State | boolean | `true` or `false`; the key is absent until the adopter sets it | Claude Code, when the adopter chooses |
| `vault_folder` | string, a `directory` setting | An absolute or `~` folder; absent until the adopter sets it, with no default | Claude Code, when the adopter chooses (M1, #5) |

The `status_line` option's effect is the `statusLine` key of the user settings, written only while the option
is on ([status line](status-line.md), M1, #7). The `auto_update` option's effect is the plugin's
`extraKnownMarketplaces` entry ([update](update.md)). The `subscription_billing` option's effect is the
contract's Billing part, loaded only while the option is on (#189).

Claude Code keeps the state across an update and deletes it when the plugin is uninstalled from its last
scope. It never reads a project's or a folder's settings for it.

## Antigravity CLI (M3, #59)

Antigravity CLI rejects `userConfig` in `plugin.json` under `agy plugin validate --strict`. The adopter's
option values live in `~/.gemini/config/plugin_data/tightship/options.toml` (`${PLUGIN_DATA}/options.toml`),
which Antigravity CLI preserves across plugin updates:

```toml
contract = true
memory = true
status_line = true
auto_update = true
subscription_billing = true
vault_folder = "~/ai-memory"
```

| Attribute | Type | Domain | Written by |
| --- | --- | --- | --- |
| `contract`, `memory`, `status_line`, `auto_update`, `subscription_billing` | boolean | `true` or `false`; an absent file or key means `true` | `install.sh` / `install.ps1` or the adopter |
| `vault_folder` | string | An absolute or `~` folder; absent or empty until set | `install.sh` / `install.ps1` or the adopter |

## Cursor (M2, #58)

The editor shows options in Customize → Configure from the manifest `variables`, but hooks and the binary
read state only from `$HOME/.cursor/tightship/options.json`, which `tightship options` writes:

```json
{
  "contract": true,
  "memory": false,
  "status_line": true,
  "auto_update": true,
  "subscription_billing": true,
  "vault_folder": "/home/adopter/ai-memory"
}
```

| Attribute | Type | Domain | Written by |
| --- | --- | --- | --- |
| `contract`, `memory`, `status_line`, `auto_update`, `subscription_billing` | boolean | `true` or `false`; an absent file or key means `true` | The installer, `tightship options set`, or the adopter |
| `vault_folder` | string | An absolute or `~` folder; absent until set | `tightship options set` or the adopter |

`tightship options list` prints the file as pretty-printed JSON, or `{}` when it does not exist.
`tightship options reset` removes the file. Uninstall removes `$HOME/.cursor/tightship/` whole (M2, #72).

## Codex (M4, #142)

The installer writes the five boolean choices and the optional `vault_folder` to
`${CODEX_HOME}/tightship/options.toml`. The default Codex home is `~/.codex`. Reinstalling preserves
the saved values for options the adopter leaves unspecified.

The user-level session hook and the installed skill launcher both read the durable options through
the shared parser. The contract and memory options independently control the context sent to the
session. The handoff skill checks the effective memory option before using the same configured vault
as the hook.
