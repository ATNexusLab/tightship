# Install tightship for Codex

English · [Português](README.pt-BR.md)

Use Codex CLI 0.174.0 or later. Memory also needs Git. The installer verifies the release archive,
registers a local marketplace, and enables `tightship@tightship` through Codex. See the
[support matrix](../README.md#codex) for results by operating system and surface.

## Install and review the hooks

On macOS and Linux:

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/install.sh | \
  sh -s -- --harness codex
```

On native Windows, in PowerShell:

```powershell
& ([scriptblock]::Create((irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1))) `
  -Harness codex
```

Check that `codex plugin list` shows `tightship@tightship` enabled. Open a local Codex session and
review the Tightship user hooks in `/hooks` in the CLI or **Settings → Hooks** in the desktop app.
The startup hook supplies the contract and vault context once trusted. The end hook releases the
session's claim on the installed version. When review is pending or policy blocks the hooks,
Codex skips them. Start a new session after approval. Type `$tightship:` to choose a skill or
command, for example `$tightship:handoff claim`.

On Windows, see [Smart App Control](../README.md#windows-and-smart-app-control) if the binary is
blocked.

## Options

Edit `tightship/options.toml` in your Codex home (`~/.codex` by default, or `CODEX_HOME` when set).
You can also rerun the installer to change options. It keeps saved values for unspecified options.

| Option | Effect |
| --- | --- |
| `contract` | Loads the working contract and the project map. |
| `memory` | Loads scoped vault context and adds a checkpoint on compaction. |
| `vault_folder` | Points to your Git vault. The installer offers `~/ai-memory` when memory is enabled. |
| `status_line` | Configures the native CLI footer and terminal title together. |
| `auto_update` | Checks for promoted releases and stages verified updates. |
| `subscription_billing` | Says you pay by subscription, so a subagent's cost estimate shows tokens; off, for API billing, it adds dollars. |

The five boolean options default to `true`. A vault path is required for memory to read or write
notes. The installer can initialize a vault, or you can point it at your existing vault from another
harness. With the contract off, you can still invoke workflow commands and skills. With it on,
`$tightship:contract` reloads the enabled contract text on demand.

The footer shows the remaining 5-hour and weekly allowances Codex reports, context remaining, and the
model with its reasoning effort. The title preset uses activity, project, and task progress. When
you turn the option off, tightship restores the prior footer and title settings it still owns,
including an absent key. After editing the file directly, start a session so the trusted startup hook
syncs the settings, then reopen the CLI to pick them up.

### Using the workflow without the contract

`$tightship:bootstrap` writes the same project instructions with either setting. Those instructions
add project-specific rules and omit the global rules, so disabling the contract leaves those rules
out of the session. The manual `$tightship:contract` skill respects the option and loads no contract
text while it is off.

## Update

With automatic updates enabled, the startup hook checks GitHub Releases. The next eligible session
activates a staged release after prior sessions release the current version. Options, vault path,
and hook approval carry over, and the first session on the new version reports the update once.
To update manually, close local Codex sessions and rerun the installer from the desired release.

The installer stops when the version you install is already there with different files, as a local build
can be. Uninstall first, or install the build into a throwaway `CODEX_HOME`.

## Uninstall

Close local Codex sessions. In the Codex home, read `tightship/active-version` and look under
`tightship/releases/<version>/bin/` for your platform's binary. Copy it outside the Codex home,
then run the copy and pass your actual Codex home path. For example, with the default home:

```sh
/path/to/copied/tightship uninstall-local "$HOME/.codex"
```

```powershell
& 'C:\path\to\copied\tightship.exe' uninstall-local (Join-Path $HOME '.codex')
```

Uninstall removes the marketplace, the plugin, the two user hooks, and tightship's installation state.
It restores the prior terminal settings it still owns and preserves your vault and unrelated Codex
settings. Rerun the same command if removal fails partway.

## Migration

For a first Codex install, keep the vault you already use in another harness and select the same
`vault_folder`. If you previously copied Tightship workflow pieces into Codex by hand, remove those
copies and their hook entries after the native install is working. Keep your own instructions,
skills, settings, and vault. Reopen Codex and check that the Tightship skills appear once and the
hook review shows only one Tightship handler for each of the two events.
