# Codex native integration qualification evidence

Recorded on 2026-12-04 using Codex CLI 0.174.0 on macOS 27.2.1 (arm64). Install and upgrade use a
fixture marketplace and two local fixture versions. The full Tightship scenarios run in #180–#184
and the release-candidate surface checks run in #185.

## Results

| Scenarios | Probe result | Observation |
| --- | --- | --- |
| 1 | Passed with a live session | `plugin add --json` selected `probe@tightship-qualification` at 1.0.0. Invoking `$probe:probe` returned `QUALIFICATION_REFERENCE_1.0.0 qualify-179-exact-arg`, including the marker from the skill's relative reference. |
| 2 | Passed with the recording provider | Startup sent the full contract, map, and scoped memory as developer context. The first request after `/compact` and the first continuation inside the automatic-compaction turn each sent the full contract and exactly one checkpoint. Both passed with local compaction and with Responses compaction v2. |
| 3 | Passed with the recording provider | Disabling contract suppressed contract and map at startup and suppressed contract after compaction. Memory remained active. Disabling memory suppressed its startup payload and its checkpoint. Contract remained active. Pending hook trust produced zero fixture markers in developer context at startup and after automatic compaction. |
| 5 | Passed with a live session | The verifier confirmed both fixture file contents, including the untracked file. Native `apply_patch` rejected the direct write under read-only permissions. The MCP shell wrote inside the copy, and macOS denied its write to the original with `Operation not permitted`. A separate write to shared temporary storage was also denied. Original Git status and tracked and untracked file hashes matched before and after. |
| 6 | Passed for native selection and hook approval | Reinstalling through the same marketplace selected 1.0.1 and retained the user hook's approval hash. A fresh thread sent the 1.0.1 release marker, full contract, and scoped memory without another review. The updater, rollback, cleanup, and uninstall remain in #183. |
| 7 | Passed for the live two-window footer and title activity | Native account data supplied 300-minute and 10,080-minute windows. At 80 columns the four footer items fit on one line with `GPT-6.2-Astra ultra`. At 60 columns the model label was ellipsized while both allowances and the context item remained readable. Title output included the project and animated spinner. |

The contract probe compared the **8,000-character fixture contract** byte for byte, excluding the
surrounding hook context. Its SHA-256 was
`e0518117c471d7cc5913850ed7c31c44367494eba767b41d18701e9414b07690` for the source, startup, and both
post-compaction paths with each compaction protocol. The actual rendered Tightship contract and vault
payloads are covered by #181.

The verifier run with the default MCP approval mode refused both write checks before the shell ran.
With `approval_mode = "approve"` scoped to the two fixture tools, both reached the shell while
direct editing remained under the read-only session policy. This configuration is needed when
qualifying the production MCP shell under an approval policy of `never`.
[Codex 0.174.0 config schema][config-schema]

The pinned title source recognizes `task-progress` and displays progress from `update_plan`.
Runtime rendering of that item is pending a session that exposes the plan tool.
The installed one-window footer and restoration are covered in [#184](#184-native-terminal-displays).
[Native title items][title-items]

### Baseline coverage

| Baseline segment | Native items in 0.174.0 |
| --- | --- |
| Folder, branch, model, and effort | Title `project`, footer `git-branch`, and footer `model-with-reasoning`. The preset omits the branch to leave room for allowances. |
| Context | `context-remaining` or `context-used`. Separate `total-input-tokens` and `context-window-size` items can show the counts. |
| Five-hour and seven-day gauges | `five-hour-limit` and `weekly-limit` show remaining allowance. The native footer has no reset-time fields for these items. The session status overlay showed both reset times. |
| Pull request | `pull-request-number` supplies the number. The native lists have no PR review-state item. |
| Repository owner/name, worktree name, and agent name | No dedicated native item in either list. The project item can show the directory name. |

The mappings use the versioned native item definitions.
[Baseline segments](../../docs/work/specs/status-line/show-the-status-line.md#render-stdout)
· [Native footer items][footer-items] · [Native title items][title-items]

## Local surfaces

| Surface | Result |
| --- | --- |
| macOS CLI | Observed at 0.174.0. See the results above. |
| Linux CLI | Pending a Linux host. Run the verifier checks directly in production as specified. |
| Native Windows CLI | Pending a native Windows host. Run the verifier checks directly in production as specified. |
| ChatGPT desktop app on macOS | Pending a desktop build for a local Codex session. |
| ChatGPT desktop app on Windows | Pending a desktop build for a local Codex session on native Windows. |
| Codex IDE extension | Documented unavailable for plugins. [Codex plugin availability](https://learn.chatgpt.com/docs/plugins#use-plugins-from-a-supported-surface) |

[config-schema]: https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/config.schema.json
[footer-items]:
    https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/tui/src/bottom_pane/status_line_setup.rs
[title-items]: https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/tui/src/bottom_pane/title_setup.rs

## Tightship package acceptance for #180

On macOS arm64, the POSIX and PowerShell installers both verified and installed the locally
packaged Tightship 1.4.1 into separate Codex homes with spaces in their paths. The fixture used
the real macOS binary and stand-ins for the other platform files. Codex CLI 0.174.0 listed
`tightship@tightship` as enabled at 1.4.1 in both homes.

In each home, the native review showed one user-level `SessionStart` hook. After approval,
the app server reported the hook as trusted and emitted the start and completion events.
It listed 26 enabled plugin skills. An explicit invocation of each of the 10 shipped commands
in each home delivered its canonical instructions and a distinct argument to the loopback
recording provider. The references matched installed skill names and verifier document paths.
The CLI skill picker also resolved and submitted `$tightship:audit` with its argument.

The native Windows PowerShell and hook acceptance remains pending a Windows host.

## Tightship package acceptance for #181

Verified with Codex CLI 0.174.0 on macOS 27.2.1 (arm64), using the installed package and the loopback
recording provider. The startup developer message matched the 17,067-byte hook response byte for
byte, including the full rendered contract, the project map, and its pinned notes. The first request
after manual compaction and the immediate continuation after in-turn automatic compaction matched the
9,385-byte response, including exactly one checkpoint. Both compaction paths passed with local
compaction and Responses compaction v2.

All four contract and memory combinations behaved as configured on startup and after manual and
automatic compaction. Pending hook approval contributed no context. A vault with a file in place of
its `notes/` directory left the contract and map intact and the turn completed.

A reinstall reconciled the pre-context hook in place and preserved a neighboring user hook. Codex
marked the Tightship handler modified when the context limit changed. After approval, reinstalling
with the same declaration preserved its approval hash.

An explicit invocation of each installed skill delivered its instructions to the recorder.
The contract launcher printed each enabled part byte for byte, with no text for disabled parts.
The handoff skill supplied the effective memory check and the release argument. Through the installed
Codex launcher and the built Antigravity CLI launcher, release and claim worked in both directions
on one fixture vault. Each claim returned the same scoped record and removed it locally and from the
fixture remote after sync. The unrelated scope and the vault state during the disabled-option check
were preserved.

## Tightship package acceptance for #182

The installed Tightship 1.4.1 package exposed `$tightship:adversarial-verifier` on macOS arm64 with
Codex CLI 0.174.0. A recording provider received the skill and its argument. The same installation's
launcher returned verdicts for two concurrent live invocations. Each invocation read the dirty
tracked file and the untracked file, wrote a marker in its own copy, and reported the other marker
absent. The original status and file hashes matched their initial values.

The scenario 5 recording exercised the native patch path and the production MCP shell. The native
patch was rejected by the read-only sandbox. The MCP shell read both fixture files, created a file
in the copy, and received `Operation not permitted` for writes to both the original checkout and
shared temporary storage. The original status and file hashes still matched. Starting the launcher
inside an existing macOS sandbox failed the preflight and returned `unverifiable`. The skill uses
the host's normal approval flow if the parent cannot start a sandbox.

An installed `audit --only perf` used one investigator. The full audit started three investigators,
then dispatched the fourth when a slot became available. In an installed `pr-review --only perf`
run on a fixture PR, the performance investigator reported one Medium finding. The main session
confirmed it with its own instrumented run before reporting it.

Linux and native Windows still require the same checks on their production hosts.

## #183 automatic update and removal

Verified with Codex CLI 0.174.0 on macOS arm64, using two packaged releases in an isolated
marketplace and the recording provider on loopback. Both Tightship user hooks were trusted
before the upgrade. The first session downloaded and staged 1.4.2 while 1.4.1 stayed active.

Two open threads in the same app server could invoke the 1.4.1 fixture skill, and its relative
reference was still readable in the native cache. Archiving the first thread released only its
record. After archiving the second, the next thread activated 1.4.2. Its first model request
included the new contract marker, vault context, and update notice. The native hook trust and the
updated fixture skill were available without another review.

After terminating that app server, a fresh session cleared its stale session record, removed 1.4.1
from the Tightship release store, and received no repeat notice. Native uninstall removed the
plugin, marketplace, release store, and user hooks while preserving the vault and unrelated Codex
settings. The installer regression test also exercises checksum refusal, disabled activation,
selection rollback, and retry after partial uninstall.

## #184 native terminal displays

Verified the installed package on macOS with Codex CLI 0.174.0 and an isolated Codex home. The
installer wrote both native lists before Codex started. The title showed the project and animated
spinner. The controlled account endpoint reported these usage windows to the real TUI:

| Window response | Terminal width | Footer |
| --- | --- | --- |
| Five-hour only | 80 columns | `5h 77% left`. The weekly item was absent. |
| Five-hour and weekly | 80 columns | `5h 77% left` and `weekly 46% left` fit on one line with the context and `GPT-6.2-Astra ultra`. |
| Same two windows after resize | 60 columns | Both allowances and context stayed on the first line. The model label continued on the second. |

Editing the plugin's `options.toml` in either direction synced both native keys when the trusted
startup hook ran. When the hook restored the prior settings, the running CLI kept the footer it
loaded before the hook. Reopening it picked up the restored settings. The installer regression
test also covers absent and explicitly empty lists, repeated installation, later manual edits,
and retrying after partial uninstall. Native uninstall removed the presets and kept the screen
reader setting that Codex had added to the same table.
