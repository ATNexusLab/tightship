---
covers:
  - crates/tightship/src/hook/session/context.rs
  - crates/tightship/src/hook/session/event.rs
  - crates/tightship/src/install/lifecycle/session.rs
  - crates/tightship/src/install/lifecycle/activation.rs
  - crates/tightship/src/update/**
  - crates/tightship/src/hook/update.rs
  - crates/tightship/src/hook/integrations/marketplace_auto_update.rs
---

# Update

**Specs:** [keep the plugin updated](../../specs/auto-update/update-the-plugin.md)

What the `auto_update` [option](options.md) reads and writes. Cursor and Antigravity CLI keep two files in
the plugin's data folder (`TIGHTSHIP_DATA`), which survives an update. Claude Code keeps one key in its user
settings.

## `update.json`

Written by `tightship update`, read and cleared by `tightship hook update`:

```json
{
  "checked_at": "2026-10-23T12:00:00Z",
  "notice": { "kind": "updated", "from": "1.1.0", "to": "1.2.0" },
  "error": "cannot download https://github.com/<owner>/tightship/releases/latest/download/latest.json: ..."
}
```

| Field | Type | Domain | Written by |
| --- | --- | --- | --- |
| `checked_at` | string | RFC 3339 UTC; absent until the first check. A check starts only when it is absent or more than 86,400 seconds old | `update`, before it downloads |
| `notice` | object | `kind` is `updated` or `refused`; `from` and `to` are `X.Y.Z`. Absent when there is nothing to say | `update`; removed by `hook update` once printed |
| `error` | string | The message of the last failed check; absent after one that succeeds | `update` |

A file that is not valid JSON, or breaks the table, reads as empty and is overwritten.

## `update.lock`

An empty file that `update` creates with `create_new` and removes when it ends, so two sessions never update
at once. A lock older than 3,600 seconds was left by a process that died, and the next `update` takes it.

## The plugin's folder during a swap

`update` extracts the release into `<plugin folder>/.update/`, moves each current file aside as
`<file>.tightship-old`, and moves the new ones in. A failure moves every file back. After a swap, the
`.update/` folder and every `.tightship-old` file are removed, except a binary still running on Windows,
which the next update removes. Files under a top-level folder whose name starts with `.` stay unless the
release carries them.

## Claude Code's marketplace entry

`tightship hook marketplace-auto-update` writes `autoUpdate` on the plugin's entry in the user settings,
following the option, and creates the entry from the manifest's `repository` when it is missing:

```json
{
  "extraKnownMarketplaces": {
    "tightship": { "source": { "source": "github", "repo": "<owner>/tightship" }, "autoUpdate": true }
  }
}
```

Every other key of the file keeps its value and its order, and the file is written only when the value
changes.

## Codex active release (M4, #142)

The [Codex plugin spec](../../specs/codex-plugin/codex-plugin.md) adds versioned release directories
and a durable active-version record. The record contains the version from the verified manifest and is
replaced under the update lock after Codex selects the same installed version.

For Codex, the Tightship data directory is `tightship/` inside the Codex home. It contains
`releases/<version>/`, the local marketplace descriptor, `options.toml`, and the stable session
launcher. The `active-version` file stores the selected version followed by a newline. The launcher
reads that file to locate the release each time Codex invokes the user hook.

`lifecycle.json` records the staged version, an activation in progress, and the release in use by each
session. A session record includes the host process ID and start time when available. `SessionEnd`
releases that session's record. At startup, a missing process or a different start time clears a stale
record. An unknown host keeps its record until the session ends.

The updater verifies the archive before staging it. A startup can activate the staged version after
prior sessions and processes have stopped using the active release. The activation record enables
retry after an interruption. When `active-version` still points to the prior release, retry restores the
prior marketplace source and native selection. When it points to the candidate, retry finishes writing
the update notice. The next session start removes unused superseded releases.
