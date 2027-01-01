---
covers:
  - plugin/harnesses/claude-code/**
  - crates/xtask/src/build/harnesses/claude_code.rs
  - crates/tightship/src/hook/**
  - plugin/installer/**
---

# Claude Code plugin

**Lives in:** `dist/claude-code/`, generated and ignored by git · **Milestone:** M1, epics #1 to #6

The `tightship` plugin as Claude Code loads it: `.claude-plugin/plugin.json`, one `skills/<name>/` per
skill and per command, and `agents/<name>.md` for the subagent. Commands ship as skills, because Claude
Code documents its `commands/` folder as legacy and runs a skill as a command. A command only the adopter starts
carries `disable-model-invocation: true`, which keeps it out of the skill listing every session loads.
Those are `requirements`, `bootstrap`, `sprint`, `epic`, `handoff`, `share`, and `pr-review`. The agent can
start the rest: `docs` inside a delivery, and `sync` inside a handoff (#224).

The same folder is the plugin's catalog, `.claude-plugin/marketplace.json`, with the plugin's source `./`
(M1, #2). The manifest declares no dependency, and the catalog allows no other catalog (#140). The manifest
also declares the [options](../concepts/options.md) as `userConfig`, each a
boolean on by default (M1, #3).

Its first hooks carry the [contract](../concepts/contract.md): `hooks/hooks.json` runs one `sh` line per file
of `contract/` at `SessionStart`, each printing its part unless its options are off (M1, #4).

Its `bin/` holds the [tightship binary](tightship-binary.md) and its launcher, and its memory hooks run it at
`SessionStart`, unless the memory option is off (M1, #5); none runs on a prompt since M3 (#118). The manifest
declares `vault_folder`, a `directory` setting with no default, next to the options.

One more `SessionStart` hook, on `startup`, runs `tightship hook status-line` whatever the status line option's
state, since turning the option off is what puts the adopter's status line back. A plugin cannot set
`statusLine` itself, so the binary writes it into the adopter's user settings while the option is on
([status line](../concepts/status-line.md), M1, #7).

The status line hook's command runs `tightship hook clean` first, which removes what the companion plugins
and older versions of tightship left, from `clean.json` (#140).

Another `startup` hook runs `tightship hook marketplace-auto-update`, which sets `autoUpdate` on the
plugin's marketplace entry in the user settings from the `auto_update` option, so Claude Code installs each
release by itself ([auto-update spec](../../../specs/auto-update/update-the-plugin.md)). `tightship update`
downloads nothing here: it prints `update.txt`, which holds the commands to update now (#232).

Every hook line that runs the binary, and the status line command, calls the launcher through `sh`, so an
install that drops the executable bit still runs it (M1, #8).

**It never** gets edited. Every change goes to the canonical content or the harness definition, then
through the build.

**To try it:** `claude --plugin-dir dist/claude-code`. **To install it:**
`claude plugin marketplace add ./dist/claude-code` and `claude plugin install tightship@tightship`. Epic #8
moves the catalog to the repository root, pointing at the release's zip.
