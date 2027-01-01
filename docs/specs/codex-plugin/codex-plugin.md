# Build, install, and run the Codex plugin

> **Status:** published
> **Profile:** API
> **Module:** `harnesses/codex/`, `xtask/`, `tightship/`, `installer/`
> **Epic:** [#142](https://github.com/ATNexusLab/tightship/issues/142)
> **Requirements:** NFR-FLEX-04
> **Milestone:** M4

An adopter installs tightship as a native Codex plugin and uses the same workflow and vault they use in
the other harnesses. [NFR-FLEX-04.1](../../product/requirements/non-functional/flexibility.md#nfr-flex-04)
requires each functional acceptance criterion to pass on the minimum supported version or have a recorded
Codex limitation. The surface matrix from [#134](https://github.com/ATNexusLab/tightship/issues/134)
records where each piece loads. [#170](https://github.com/ATNexusLab/tightship/issues/170) is the
related live desktop and IDE verification work for the existing harnesses.

## Decisions this spec rests on

| Decision | Design and acceptance evidence |
| --- | --- |
| OQ-04: minimum supported version | Approved: Codex CLI 0.174.0 is the minimum version for M4. Run the build, native install, trust, startup, compaction, and verifier checks against that CLI and record the tested desktop builds separately. |
| OQ-06: contract delivery | Use a user-level `SessionStart` hook registered by the unified installer. Verify that the entire configured contract reaches developer context at startup and immediately after manual and automatic compaction, including compaction within a turn. Verify the maximum-size contract and enabled memory payloads against the minimum version's hook output limits. |
| OQ-08: status line | Approved: one tightship `status_line` opt-in configures both the native CLI footer (`tui.status_line`) and the terminal title (`tui.terminal_title`). Confirm the available item IDs on the minimum version and record which baseline segments have no native equivalent under FR-STL-01.1. |
| Hook trust | Approved: the installer registers a stable user-level hook outside the plugin bundle. The adopter reviews it through Codex on first use. Routine upgrades must preserve hook execution without adopter action. Codex 0.174.0 checks the plugin bundle's fingerprint before running an approved plugin hook. A stable launcher inside a changing bundle cannot preserve that approval. Qualify an installation design with two successive releases. Renewed review for a routine upgrade fails release acceptance. |
| Verifier isolation | Approved: an independent read-only Codex session receives the canonical verifier instructions and the claim. It gets a dedicated local MCP shell tool whose commands run in a native Codex sandbox with the private copy as the only writable root. Verify FR-VER-02 before release on macOS and directly in production on Linux and native Windows. |
| Release ownership | Approved: use a Tightship-owned local marketplace and keep versioned release directories outside the Codex cache. The stable user hook reads the active release from durable Tightship state. The updater stages and verifies the candidate. It installs through Codex on the first session start with no prior session or process using the old version, and activates only after confirming the expected selection. Codex CLI 0.174.0 removes the old native skill cache during installation. |

Sources for the integration include [native packaging](https://developers.openai.com/plugins/build/plugins),
[hook events and trust](https://learn.chatgpt.com/docs/hooks),
[Codex configuration](https://learn.chatgpt.com/docs/config-file/config-reference),
and [custom subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents).

### Qualification evidence

- **Install.** On macOS with Codex CLI 0.174.0, a temporary Codex home accepted a fixture marketplace
  through `codex plugin marketplace add` and installed a fixture through `codex plugin add`. Codex
  returned a versioned cache path. The approved M4 qualification uses this version.
  [Codex 0.174.0 plugin CLI source](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/cli/src/plugin_cmd.rs).
- **Compaction.** The documented `SessionStart` source `compact` delivers context to the immediate
  continuation. Codex 0.174.0 has a default hook output threshold of 2,500 approximate tokens.
  Check the rendered contract at the 8,000-character SRS limit with the applicable memory payload and
  confirm it reaches the continuation in full, rather than as a preview. Use one injection path per
  event to avoid duplicate checkpoints.
  [Codex hooks](https://learn.chatgpt.com/docs/hooks) ·
  [Codex 0.174.0 hook output limits](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/hooks/src/output_spill.rs).
- **Verifier.** A custom agent profile inherits the parent sandbox and approval policy. On macOS with
  Codex CLI 0.174.0, `codex sandbox` with a named profile and the private copy as the workspace root
  let a shell create a file inside the copy and refused a write to a sibling fixture repository under
  the same temporary directory. Before release, exercise a model-driven verifier run on macOS and
  check both direct editing and the shell boundary. Run those same verifier checks on Linux and
  native Windows directly in production.
  [Codex subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents) ·
  [Codex permission profiles](https://learn.chatgpt.com/docs/permissions).
- **Upgrades.** On 0.174.0, plugin hooks validate both their declaration and the content fingerprint of
  the installed bundle. An unchanged command does not preserve trust when the manifest or bundled
  content changes. The maintainer approved an explicitly installed, user-reviewed hook
  outside the changing bundle. In a temporary Codex home on macOS, the 0.174.0 app server reported both
  a user hook and a bundled hook as `trusted` after recording approval for the fixture. Reinstalling
  the fixture at a new version with identical hook commands left the user hook `trusted` and marked
  the bundled hook `modified`. This isolates the trust behavior. Release qualification still exercises
  hook execution, contract and memory delivery, and the automatic update itself across two releases.
  [Plugin fingerprint](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/hooks/src/engine/plugin_fingerprint.rs)
  ·
  [Plugin hook trust](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/hooks/src/engine/plugin_trust.rs).

## Acceptance Criteria

### Contract

| Entry point | Actor | Observable behavior |
| --- | --- | --- |
| `cargo xtask build` | Maintainer | Renders `dist/codex/` from canonical content with a native manifest, skills, platform launchers, and the installer input for the user hook. Existing targets still render and their references resolve. |
| `install.sh` and `install.ps1` | Adopter | Install the release through a Codex-recognized marketplace source. A new session discovers the enabled plugin. The installer registers the user hook. The guide points to its review in the Codex UI. |
| `SessionStart` | Codex | Supplies contract, codebase map, and memory context according to the existing lifecycle and options. A compacted session gets the contract and, with memory enabled, a checkpoint. |
| Explicit skill invocation | Adopter | Every baseline command is invocable by name through a generated skill, with the adopter's arguments. References to skills and commands resolve inside the installed plugin. |
| Verifier dispatch | Codex | Returns an independent verdict on the supplied claim, with isolation assessed separately. |
| Start after an update | Adopter | Loads the updated release with prior options and vault path, and reports the version change once without adopter action. |
| Uninstall | Adopter | Removes tightship-owned installation state according to FR-INS-06, while preserving the adopter's vault and unrelated Codex entries. |

### Request

| Input | Type | Required | Source and validation |
| --- | --- | --- | --- |
| `TIGHTSHIP_ROOT` | path | Yes | The installed launcher resolves the active verified release. |
| `TIGHTSHIP_DATA` | path | Yes | The installer and launcher use the durable Tightship data directory. Verify stability across releases. |
| Hook event input | JSON object on stdin | Yes | Codex supplies `hook_event_name`, `cwd`, `session_id` and the `SessionStart` source. Match lifecycle branches by source. |
| `contract`, `memory`, `auto_update`, `status_line` | optional TOML booleans | No | Read adopter choices through the shared option parser and defaults. |
| `vault_folder` | optional path in TOML | No | Read the existing vault path, or offer the shared default `~/ai-memory` when memory is enabled. |
| Command arguments | text | No | Preserve the text supplied with the explicitly invoked skill, subject to its canonical command rules. |

### Response

Hooks return Codex's `hookSpecificOutput.additionalContext` for `SessionStart`. Disabled behavior
contributes no context. The plugin uses existing tightship output for the contract, map, vault, and version
notice. The skill body comes from the rendered canonical piece. Codex owns the review and trust messages.

### Roles and privileges

The maintainer builds and publishes the package. The adopter installs it, picks its options, and reviews
the Tightship user hook through Codex. The guide shows `/hooks` in the CLI and Settings → Hooks
in the desktop app. Hooks run with the privileges granted by Codex and the local environment. Enterprise
policy can prevent hook execution and delegated verification.

## Business Rules

1. **One source.** Use harness data and the Codex renderer for manifests, hooks, launchers and token
   mappings. Keep one authored copy of each skill and command. Preserve explicit invocation and arguments
   for FR-SKL-02.1 using the Codex skill mechanism.
   [Skill invocation](https://learn.chatgpt.com/docs/build-skills).
2. **Context on the lifecycle.** Use one ordered context assembly per applicable event. At startup,
   honor contract and memory independently, and include the map when the contract option is on. At
   compaction, use the native compact lifecycle to inject the contract and one memory checkpoint before
   continuation. Use the existing reload entry point for manual recovery. Verify FR-CTR-01 through
   FR-CTR-09 and FR-MEM-01, FR-MEM-02 and FR-MEM-10.
3. **Shared vault.** Run the canonical memory and handoff operations on the same adopter-owned vault
   across harnesses. Reuse its format, lookup, lint, sync, expiry, and project scoping rules. Verify
   FR-MEM-03 through FR-MEM-13 and NFR-COMP-01.
4. **Verifier.** Tightship creates a private snapshot with tracked changes and untracked project files
   before starting the independent read-only session. Pass the claim and canonical verifier instructions
   to the session and return its structured verdict. Direct edits fail even in the snapshot. The dedicated
   shell tool runs commands with the snapshot as its sole writable root, without permission escalation.
   Exclude inherited writable roots and shared writable temporary directories. If snapshot creation or
   sandbox startup fails, return `unverifiable`. Both FR-VER-02 criteria must pass in the macOS release
   check. Linux and native Windows exercise the same criteria in production.
5. **Install, update, and remove.** Reuse the unified installer, durable options, promoted GitHub
   releases, SHA-256 verification, and the shared update lock and notice. Stage the archive in a new
   version directory under Tightship's data root. Keep the marketplace identity and user-hook command
   stable. Activate at the first session start after prior sessions and processes release the active
   version. Codex CLI 0.174.0 prunes the old native cache during installation, so staging leaves it
   available to those sessions. Update the marketplace source under the lock and use Codex's native
   install command.
   Verify the installed version before atomically replacing the active-version record. For example,
   an update from 1.0.0 to 1.1.0 leaves the releases in separate directories named `1.0.0` and `1.1.0`.
   Activation changes the record's value from `1.0.0` to `1.1.0`. On its next run, the stable hook
   reads that value and launches the binary in the `1.1.0` directory. Keep the prior release available
   through activation. On a failed install or activation, restore the marketplace
   source and, if Codex changed its installed selection, reinstall the prior version. With an invalid
   checksum or updates disabled, leave both release selections intact. Persist the once-only success
   notice after activation. Clean up the prior Tightship-owned release after successful activation
   at the next session start when no process uses it. Uninstall removes the Tightship marketplace
   entry, release store and user hooks while preserving unrelated settings and the vault. Codex owns
   hook approval.
6. **Local surfaces.** Qualify the CLI on macOS, Linux, and native Windows and the ChatGPT desktop app's
   local Codex sessions on macOS and Windows. Record the IDE extension's documented lack of plugin
   support. Deliver the English and Brazilian Portuguese guides, support matrix, and release checks
   with the plugin.
   [Codex plugin availability](https://learn.chatgpt.com/docs/plugins).
7. **Status line.** The installer applies both native TUI lists before the first session when
   `status_line` is enabled. The same option controls both lists after installation. Save each prior
   setting independently, including whether the key was absent. Turning the option off or uninstalling
   restores both prior states and preserves unrelated TOML settings. With the option off on a fresh
   install, leave both keys untouched. Record which baseline segments and surfaces the native lists can
   cover. The approved footer order is `five-hour-limit`, `weekly-limit`, `context-remaining`, and
   `model-with-reasoning`. Codex displays remaining allowance for the windows it reports. Omit the
   branch from the preset because its name can be arbitrarily long. The approved title order is
   `spinner`, `project`, and `task-progress`. Confirm both lists on the minimum supported CLI version.
   At 80 columns, the native footer must fit on one line and keep both available usage windows readable
   with a long model label. Shorten the preset by dropping trailing items if the live test fails.
   At 60 columns, test and record how Codex handles overflow and whether both usage windows stay visible.
   [Codex sample configuration](https://learn.chatgpt.com/docs/config-file/config-sample) ·
   [Rate-limit items](https://github.com/openai/codex/issues/48582).

## Errors

| Condition | Behavior |
| --- | --- |
| Hook trust pending or blocked by policy | Codex skips the hook. The install guide describes the native review path and the effect on the contract and memory. |
| Hook failure or invalid input | Use the shared diagnostics and let the session continue under NFR-REL-01. |
| Source registration or enablement fails | Report install failure through the existing installer diagnostics. A retry must preserve unrelated config and existing choices. |
| The installed release has the same version and different files | The installer fails before it writes anything and says to uninstall first, or to install into a throwaway `CODEX_HOME` (#245). |
| Release checksum differs | Keep the current installed version and use the existing refusal notice under FR-INS-10.4. |

## Side Effects

Installation may create a marketplace source, enable tightship in Codex config, register the stable
user hook, and write options to plugin data. Codex records hook review. Memory writes use the existing
vault and its rules.
Updating may replace the installed artifact and write the existing update state. Run the shared
identity, secret, vault-content, and canonical-reference checks on the release artifact.

## Acceptance Scenarios (Gherkin)

### Scenario 1 — Install and invoke the workflow

**Given** a supported Codex installation and a promoted tightship release

**When** the adopter installs the plugin, reviews its hooks, and invokes each baseline command by name

**Then** Codex loads each canonical command with its arguments, and every internal reference resolves.

### Scenario 2 — Start and compact a session

**Given** trusted hooks and contract and memory enabled

**When** a session starts and then compacts manually or automatically

**Then** startup receives the full contract, map, and scoped memory context, and the first continuation
receives the full contract and exactly one checkpoint.

### Scenario 3 — Honor options and trust

**Given** a user who toggles contract and memory independently or has pending hook trust

**When** a session starts or compacts

**Then** a disabled option contributes no corresponding context, and a pending hook contributes none
until the user trusts it.

### Scenario 4 — Pass a handoff across harnesses

**Given** both harnesses point to the same vault

**When** a handoff is released in one and claimed in the other

**Then** both operate on the same record under the existing state transitions and vault rules.

### Scenario 5 — Verify an independent claim

**Given** a claim and a repository with an uncommitted change

**When** the verifier is dispatched and attempts direct file editing and a check that writes files

**Then** it returns an independent verdict, direct editing is refused by the harness, and a shell write
to the original checkout is blocked. The check can write in its private copy, and the original working
tree is identical to its starting state.

### Scenario 6 — Upgrade, retry, and remove

**Given** prior options, a vault, and unrelated Codex settings

**When** the updater sees a valid or invalid release, or the adopter disables updates or uninstalls

**Then** a valid enabled update preserves choices, runs the new version's contract and memory hooks, and
reports the version change once without user action. An invalid checksum or disabled update leaves the
installed version in place, and uninstall preserves the vault and unrelated settings.

**Given** a verified release is staged and a running session still uses the prior release

**When** another session starts while the prior release is in use

**Then** both sessions can still use the prior release. After those sessions end, the next session
activates the candidate. A subsequent session start removes the prior release after its last process exits.

### Scenario 7 — Configure and restore the native footer and title

**Given** an existing footer list and an absent title key, and the converse case

**When** the adopter installs with `status_line` enabled, then disables it or uninstalls

**Then** both native lists are active before the first session, and disabling or uninstalling restores
each prior list or preserves its original absence. A fresh install with the option off leaves both keys
untouched.

**Given** Codex reports the 5-hour and weekly allowances for the current account

**When** the adopter opens the CLI with `status_line` enabled

**Then** the footer shows the remaining allowance for each reported window. If Codex reports only one
window, the footer shows that window.

**Given** both usage windows are available and the selected model has a long label

**When** the terminal is resized to 80 columns

**Then** the footer fits on one line and both remaining allowances stay readable.

### Scenario 8 — Document surface results

**Given** the release candidate on the listed surfaces

**When** the maintainer checks the plugin pieces and both terminal displays

**Then** the matrix reports the observed behavior, and each unavailable piece has a reason.

## Architecture impact

Add Codex to the build's harness renderers, the binary's harness adapters and the release deployment
map. Trace startup, compaction, hook review, and update through the native plugin lifecycle. Add the
Codex distribution artifact and its verification to the existing release checklist.

## Data model impact

Reuse the [options](../../system/data-model/options.md), [vault](../../system/data-model/vault.md),
and [update state](../../system/data-model/update.md) models. Record the qualified Codex paths and
ownership for its marketplace source and enabled entry. Extend the existing
[status-line settings record](../../system/data-model/status-line.md) to capture the prior value or
absence of each of the two Codex keys.

The Codex release store contains directories named by release version. The active-version record holds
one required version string from the verified release manifest. The installer creates the record and
the updater replaces it under the shared update lock. The user hook resolves it inside the release
store. The marketplace and installed Codex plugin must select the same release before a success notice
is published.

## Out of Scope

- Zed integration and verification under this epic. Existing Zed coverage belongs to NFR-FLEX-08.
- Cloud sessions and workspace-managed plugin distribution. M4 covers local checkouts.
- Public OpenAI plugin directory submission. Tightship requires bundled lifecycle hooks.
- Standalone installation of skills in the IDE extension as a second distribution. The support matrix
  accounts for the extension.
- New canonical workflow behavior, a new vault format, and third-party companion plugins.

## Task Breakdown

| # | Title | Scope | Acceptance criterion | Depends on | Issue |
| --- | --- | --- | --- | --- | --- |
| 1 | Qualify Codex's native integration | Version-pinned probes for marketplace, hooks, verifier, footer, and local surfaces. Verify the approved version floor, contract delivery, and terminal display decisions and document any criterion exceptions. | Evidence for scenarios 1–3, 5–8 | — | [#179](https://github.com/ATNexusLab/tightship/issues/179) |
| 2 | Install and invoke the Codex workflow | Harness definition, renderer, skills and command references, launchers, release package and unified installation. | Scenario 1 | 1 | [#180](https://github.com/ATNexusLab/tightship/issues/180) |
| 3 | Deliver session context and share the vault | Native hook transport, startup and compact routing, options, handoff and fail-open behavior. | Scenarios 2–4 | 2 | [#181](https://github.com/ATNexusLab/tightship/issues/181) |
| 4 | Dispatch and isolate the verifier | Render the canonical verifier, connect native dispatch, and enforce the private-copy boundary. | Scenario 5 | 2 | [#182](https://github.com/ATNexusLab/tightship/issues/182) |
| 5 | Upgrade and remove the Codex installation | Validate release integrity, preserve data and unrelated config, prove automatic upgrade with working hooks, and support uninstall. One consumer uses each owned installation entry: this Codex plugin. | Scenario 6 | 3 | [#183](https://github.com/ATNexusLab/tightship/issues/183) |
| 6 | Configure and restore the native terminal displays | Apply both lists with the shared opt-in and restore their prior values. | Scenario 7 | 1, 2 | [#184](https://github.com/ATNexusLab/tightship/issues/184) |
| 7 | Verify and document each Codex surface | Bilingual guide and matrix, release checklist, evidence or reason for each acceptance criterion. | Scenario 8 and NFR-FLEX-04.1 | 3, 4, 5, 6 | [#185](https://github.com/ATNexusLab/tightship/issues/185) |
