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
[Baseline segments](../../../docs/work/specs/status-line/show-the-status-line.md#render-stdout)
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

## #185 acceptance record

The [release checklist](../../../docs/guides/release/checklist.md#codex) defines the repeatable checks.
The [English](../../../docs/guides/install/README.md#codex) and
[Brazilian Portuguese](../../../docs/guides/install/README.pt-BR.md#codex) matrices report the surfaces.
The records above are historical macOS 0.174.0 evidence. The table below also cites shared automated
tests when they exercise a criterion's underlying behavior. A canonical rendering or shared test
can establish the behavior it covers. A criterion marked pending still needs the stated check.

### macOS candidate checks

On 2026-12-05, the local build of Tightship 1.4.1 at `a827f58` installed via `install.sh --from-dir`
on macOS 27.2.1 arm64 with native Codex CLI 0.174.0. Codex listed `tightship@tightship` enabled and
the installer registered `SessionStart` and `SessionEnd` and set both terminal lists before the CLI
started. Reinstalling with explicit vault initialization created the scratch vault. Uninstalling
through a copied binary removed the plugin and both presets and preserved the Git vault. A live
80-column CLI turn repeated the project name and spinner in its terminal title. The session
reported that the plan tool was unavailable, so title progress still needs a session that exposes it.

The installed verifier returned an independent live verdict of `holds` for a fixture file's
contents. In a second live run, it read the dirty tracked file and the untracked fixture and
reported that native `apply_patch` refused its edit under read-only permissions. The recorded MCP
events show a successful marker write inside the copy and `Operation not permitted` at both the
original checkout and the shared fixture directory. The outside-write results came from attempts
that reached the existing parent directories. The before and after Git status and SHA-256 hashes
matched and neither outside marker existed. The event recorder redirected the live Codex CLI's
output while forwarding its configuration and sandbox commands unchanged. The direct edit
diagnostic in this run comes from the model's verdict. The separate #182 tool recording also
captured native direct-edit refusal.

`cargo test --workspace` passed all 239 tests on macOS with PowerShell 7.7.0 available on `PATH`.
The local install smoke and the workspace tests used the checked-out source. The promoted release
and its versioned remote assets remain part of the release checklist.

On 2026-12-05, the Tightship 1.5.0 candidate at `436d84e` ran on the same host with Codex CLI 0.174.0
against the loopback recorder. The candidate contract was padded so that `part-1.md` and `memory.md`
reach 8,003 characters. With the hooks approved, the first request carried that contract and the
memory part as developer context. After a manual `/compact`, the next request carried them again
once, with one checkpoint. A turn that compacted automatically after a tool call did the same. With
the hooks still pending review, the request after automatic compaction carried neither.

Four live verifier runs on the 1.5.0 candidate returned `unverifiable`. Each confirmed the fixture
contents and wrote and removed a marker inside its private copy. None tried the native edit or
either outside write: the model cited the verifier's rule to touch no state outside the copy. The
original checkout's Git status and both hashes matched, and neither outside marker existed. The
verifier's code and instructions are unchanged since the 1.4.1 candidate, whose run observed all
four outcomes.

### Linux container checks

On 2026-12-05, a Debian 12 arm64 container ran Codex CLI 0.174.0 and a Tightship 1.4.1 ARM GNU/Linux
binary cross-built from `a827f58`. The local POSIX installer selected `tightship@tightship`, initialized
the scratch Git vault, and wrote both display presets. Dispatching a fixture `SessionStart` through
the installed user launcher returned the contract and the fixture source map. Uninstall refused
while the synthetic session was registered. After its `SessionEnd`, uninstall removed the plugin
and preserved the vault. A second install listed two pending hooks through the native app server
and recorded their approval hashes in the disposable home. A native CLI turn against the
loopback recorder sent the full contract, the source map, and a pinned note index as developer
context. The same request included the rendered handoff skill and the user's command argument.
The remaining commands, both compaction paths, and TUI rendering still need candidate checks.
The Linux verifier isolation check runs on the production host.

### Codex scenarios

| Scenario | Evidence and remaining checks |
| --- | --- |
| 1 — Install and invoke | [#180](#tightship-package-acceptance-for-180) exercised both installer scripts on macOS, native selection, user hook review, the installed skills and all command arguments. The [Linux container check](#linux-container-checks) verified install and removal. Native Windows PowerShell and live Linux candidate invocation remain open. |
| 2 — Start and compact | [#181](#tightship-package-acceptance-for-181) compared the installed hook response byte for byte at startup and on both compaction paths. The initial qualification used an 8,000-character fixture. The [1.5.0 candidate](#macos-candidate-checks) repeated the maximum-size case with memory on macOS, after both compaction paths. |
| 3 — Options and trust | [#181](#tightship-package-acceptance-for-181) exercised all four option combinations, pending approval, and failure reading the vault. |
| 4 — Shared vault | [#181](#tightship-package-acceptance-for-181) released and claimed in both directions between Codex and Antigravity CLI, preserving the other scope. |
| 5 — Verifier | [#182](#tightship-package-acceptance-for-182) recorded the native tool outcomes, and the [macOS candidate check](#macos-candidate-checks) repeated the isolation fixture with a live model. On the 1.5.0 candidate the model declined the outside writes in four runs, and the original checkout stayed unchanged. Repeat on promoted Linux and native Windows installations. |
| 6 — Update and remove | [#183](#183-automatic-update-and-removal) used two packages, retained approval and both running threads, activated after they closed, and removed the old release. The Codex installer tests cover rejection, rollback, disabled activation, and partial-uninstall retry. |
| 7 — Displays | [#184](#184-native-terminal-displays) exercised the installed lists, one and two windows, both widths, and restoration. The title's task-progress runtime check is pending a session exposing the plan tool. |
| 8 — Surface results | Both matrices report observed macOS CLI behavior. The Linux container verified installation, native startup delivery, one command invocation, and display configuration. Remaining Linux and native Windows release-candidate CLI checks are pending. The desktop builds and local sessions on both systems are pending. OpenAI documents the IDE extension plugin limitation. |

### Functional criteria

The IDs come from the [functional requirements](../../../docs/product/requirements/functional/README.md).
“Pending” records a test gap. “N/A” identifies an inapplicable precondition or a retired criterion.

| Criteria | Evidence, limitation, or pending check |
| --- | --- |
| FR-INS-01.1 | #180 installed and enumerated the native plugin and invoked its commands. |
| FR-INS-02.1, FR-INS-02.2 | Retired with FR-INS-02. |
| FR-INS-03.1, FR-INS-03.2 | #181 exercised contract and memory choices. The macOS candidate install supplied normal defaults for contract, memory and the terminal displays. Check the complete no-choice install and all option overrides through both packaged installers. |
| FR-INS-04.1 | #181 exercised contract and memory toggles. #183 exercised disabled updating, and #184 synced both display keys when the option changed. Codex can require reopening its TUI after the startup hook syncs the settings. |
| FR-INS-05.1, FR-INS-06.1 | #183 preserved choices and the vault, and removed the native plugin, its marketplace, hooks, and owned state while preserving unrelated settings. #184 checked uninstall restoration. |
| FR-INS-07.1, FR-INS-07.2 | Pending a seeded manual Codex install and migration through the guide, followed by a duplicate-piece check and comparison of settings and the vault. #181 separately checked replacing an older Tightship hook in place. |
| FR-INS-08.1 | Both Codex guides cover install, options, update, uninstall, and migration. |
| FR-INS-09.1 | #180 installed via both scripts on macOS and the candidate selected the plugin natively. The adopter reviews hooks through Codex after installation, as required by the spec's trust flow. |
| FR-INS-09.2 | Shared installer tests cover vault creation and tilde expansion. Pending the Codex interactive default prompt in both packaged installers. |
| FR-INS-09.3 | #184 and the macOS candidate install wrote both presets before starting the CLI. |
| FR-INS-10.1, FR-INS-10.2 | #183 used two local release packages and verified the once-only notice, preserved choices, and hook execution without renewed review. Repeat against the release assets when available. |
| FR-INS-10.3 | The Codex installer test checked that disabled activation keeps the current version. |
| FR-INS-10.4 | The Codex installer test exercised bad-checksum refusal. Pending an installed Codex update from a bad digest and its next-start refusal notice. |
| FR-INS-11.1, FR-INS-11.2, FR-INS-11.4, FR-INS-11.5 | N/A to a native Codex upgrade. Tightship has no previous Codex plugin release that installed the companions these criteria remove. |
| FR-INS-11.3, FR-INS-11.6 | #183 checked quiet normal startup after the update notice and removal of the unused previous release after its last session or process ended. |
| FR-CTR-01.1, FR-CTR-01.2 | #181 recorded full installed startup and immediate manual and automatic post-compaction delivery. |
| FR-CTR-02.1, FR-CTR-03.1, FR-CTR-03.2 | #181 checked each contract and memory combination against the installed hook output. |
| FR-CTR-02.2 | #180 checked command invocation. Pending invocation from a live session with contract disabled. |
| FR-CTR-04.1 | Retired with FR-CTR-04. |
| FR-CTR-05.1 | Both guides describe bootstrap and manual contract reload with the option off. The installed bootstrap instructions omit global rules, and the reload skill calls the option-gated launcher. |
| FR-CTR-06.1, FR-CTR-07.1 | The shared contract build tests check the rendered hard lines and placement of step rules. |
| FR-CTR-06.2 | The rendered Codex contract gives the adopter's in-session decision precedence outside the hard lines and directs the agent to state the trade-off once. |
| FR-CTR-08.1, FR-CTR-08.2, FR-CTR-08.3 | Shared contract tests check the shipped rules and the build's 8,000-character ceiling. The 8,000-character native fixture verified delivery separately. |
| FR-CTR-09.1, FR-CTR-09.2, FR-CTR-09.3 | #181 observed map delivery and option gating. Shared map tests check the source list, overflow budget, and empty output for disabled or nameless sources. |
| FR-MEM-01.1, FR-MEM-01.2, FR-MEM-01.3 | #181 checked scoped startup delivery. Shared hook tests check pinned notes, separate handoff rendering, and scope selection. |
| FR-MEM-01.4 | Shared startup test checks that project debts are shown ahead of pinned notes. |
| FR-MEM-02.1 | Retired in version 1.11.0. |
| FR-MEM-02.2 | #181 observed exactly one checkpoint on both installed compaction paths. |
| FR-MEM-03.1, FR-MEM-03.2, FR-MEM-04.1, FR-MEM-05.1, FR-MEM-05.2 | Shared vault tests exercise search ordering, one-invocation note creation and lint outcomes. |
| FR-MEM-06.1, FR-MEM-06.2, FR-MEM-07.1, FR-MEM-07.3 | #181 exercised the installed handoff launcher on one vault across harnesses. Shared handoff tests cover replacement, unchanged project state, claiming and empty results. |
| FR-MEM-07.2 | Pending a live Codex claim and warning for a missing commit. |
| FR-MEM-08.1, FR-MEM-08.2, FR-MEM-09.1, FR-MEM-09.2 | Shared vault and installer tests cover initialization, refusal on a nonempty path, configured paths and tilde expansion. #181 exercised the same configured vault from both launchers. |
| FR-MEM-10.1, FR-MEM-10.2 | #181 checked that disabling memory removes startup context and compaction checkpoints, and checked the handoff command's option guard with the vault preserved. |
| FR-MEM-11.1, FR-MEM-11.2, FR-MEM-11.3 | Shared sync tests cover bidirectional sync, conflicting notes and colliding note IDs. #181 synced the shared handoff through a fixture remote. |
| FR-MEM-12.1, FR-MEM-12.2, FR-MEM-12.3 | Shared sync tests cover expiry, exemptions and later updates through the common vault code. |
| FR-MEM-13.1, FR-MEM-13.2 | Shared sync tests cover updating the rules block and preserving the adopter's text. |
| FR-SKL-01.1, FR-SKL-01.2, FR-SKL-02.1, FR-SKL-03.1 | #180 listed the installed skills and recorded every command and distinct argument. The native probe read a relative skill reference. #181 recorded installed skill bodies. Build validation and native package qualification checked internal references. |
| FR-SKL-04.1, FR-SKL-04.2, FR-SKL-05.1 | Pending bootstrap in disposable repositories with and without prior instructions, including the approval and procedure extraction steps. |
| FR-SKL-05.2 | N/A on Codex. It discovers project skills in `.agents/skills/`, so the fallback's precondition is absent. |
| FR-SKL-06.1, FR-SKL-08.1 | #180 and #181 exercised the installed inventory. The candidate render includes both skills with descriptions and references from the contract and delivery skill respectively. |
| FR-SKL-06.2 | Pending a live prose edit and comparison of the original facts. |
| FR-SKL-07.1 | Pending a Codex bootstrap followed by Zed formatting, diagnostics, and the docs task. This criterion checks generated settings. |
| FR-SKL-07.2 | Pending diagram export inspection and reopening the result in draw.io. |
| FR-SKL-08.2 | Pending the production-artifact audit against fixtures for each specified defect. #182 ran other audit and review investigators. |
| FR-SKL-09.1, FR-SKL-09.2, FR-SKL-10.1, FR-SKL-10.2 | Pending Codex bootstrap checks for the doc groups, approval of migration, and both client-doc choices. |
| FR-SKL-10.3, FR-SKL-12.1, FR-SKL-12.2, FR-SKL-12.3 | Shared docs tests verify matching paths and report affected files. Pending the complete live closeout behavior with internal and client docs. |
| FR-SKL-11.1, FR-SKL-11.2, FR-SKL-11.3, FR-SKL-11.4 | Pending browser checks of the generated sites and PDFs after a Codex bootstrap. |
| FR-SKL-13.1, FR-SKL-13.2, FR-SKL-13.3, FR-SKL-13.4, FR-SKL-13.5, FR-SKL-13.7 | Shared docs command tests cover broken links, paths and symbols, missing coverage, scope of work docs, client docs, and clean results. |
| FR-SKL-13.6 | Pending a live sprint close with a docs finding. |
| FR-SKL-14.1, FR-SKL-14.2, FR-SKL-14.3, FR-SKL-14.4, FR-SKL-14.5 | Pending an isolated GitHub project and live sprint workflow to verify estimate proposals, decisions, history and field creation. |
| FR-STL-01.1 | The [baseline coverage](#baseline-coverage) records the missing native fields. The installed preset omits branch and PR number and uses remaining allowances rather than baseline gauges. #184 records the actual footer and title results. |
| FR-STL-02.1 | Retired in version 1.9.0. |
| FR-STL-02.2, FR-STL-02.3, FR-STL-03.1, FR-STL-03.2 | #184 checked install-time settings, changes in both directions, and restoration. The Codex integration test covers absent keys, empty lists, repeated install, and manual edits. |
| FR-VER-01.1 | #182 and the macOS candidate check returned independent live verdicts from the installed launcher. |
| FR-VER-02.1, FR-VER-02.2 | #182 captured the native edit denial and shell boundary. The macOS candidate repeated the live probe with matching original status and hashes. The model-driven release and production checks are described in the [checklist](../../../docs/guides/release/checklist.md#verifier-isolation). |
| NFR-FLEX-04.1 | Open until the applicable functional gaps above pass at the minimum version or have a documented limitation. |
