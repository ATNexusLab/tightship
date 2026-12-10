# Installation — `INS`

How the plugin is installed, configured, updated, removed, and how the pre-plugin install moves to it.

![Use cases: installation](../diagrams/use-cases-install.drawio.svg)

<a id="fr-ins-01"></a>

## FR-INS-01 — Install through the harness's plugin mechanism

> As an adopter, I want to install the workflow the way my harness installs any plugin, so that I need no
> manual copy.

The system shall be installable from this repository with the harness's own plugin commands.

| Attribute | Value |
| --- | --- |
| Rationale | The pre-plugin install merges files into a user directory by a guided script, which reaches one harness. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-INS-01.1** — Given a machine without the workflow, when the adopter runs the harness's plugin
  commands the install guide lists, then the plugin is installed and its skills and commands are
  available.

<a id="fr-ins-02"></a>

## FR-INS-02 — Companions are installed with the plugin

> As an adopter, I want the companion plugins installed with the workflow, so that I never run it without
> them.

The system shall install the companion plugins together with the plugin in every harness whose plugin
mechanism allows it.

| Attribute | Value |
| --- | --- |
| Rationale | [BR-04](../business-rules.md#br-04) makes them required. |
| Source | Maintainer, elicitation 2026-10-14; retired by [#149](https://github.com/ATNexusLab/tightship/issues/149) |
| Priority | Must |
| Status | retired |
| Milestone | M1 |
| Since | v1.0.0, retired in v4.0.0 |

Retired in version 4.0.0, with [BR-04](../business-rules.md#br-04): the plugin installs no other plugin
([BR-05](../business-rules.md#br-05)) and removes the companions it installed before
([FR-INS-11](#fr-ins-11)).

**Acceptance criteria**

- **FR-INS-02.1** — Retired in version 4.0.0, with FR-INS-02.
- **FR-INS-02.2** — Retired in version 4.0.0, with FR-INS-02.

<a id="fr-ins-03"></a>

## FR-INS-03 — Choose the options

> As an adopter, I want to choose which options to turn on when I install, so that I get only the parts I
> use.

The system shall let the adopter enable or disable the contract, the memory layer, and the status line,
and say whether they pay for the model by subscription, at installation.

| Attribute | Value |
| --- | --- |
| Rationale | The three are optional by the maintainer's decision. A subagent's cost estimate shows tokens on a subscription and adds dollars on API billing ([#189](https://github.com/ATNexusLab/tightship/issues/189)). |
| Source | Maintainer, elicitation 2026-10-14; billing, 2026-12-09 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-INS-03.1** — Given the adopter installs, when they choose a state for each option, then each
  option is in the chosen state in the next session.
- **FR-INS-03.2** — Given the harness could not ask, when the plugin is installed, then each option is
  enabled.

<a id="fr-ins-04"></a>

## FR-INS-04 — Change a choice after installation

> As an adopter, I want to turn an option on or off later, so that I need not reinstall to change my mind.

The system shall let the adopter change the state of each option after installation.

| Attribute | Value |
| --- | --- |
| Rationale | An adopter learns what they need by using the workflow. |
| Source | Analysis 2026-10-14, approved by the maintainer |
| Priority | Should |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-INS-04.1** — Given an option is enabled, when the adopter disables it, then the next session runs
  with it disabled.

<a id="fr-ins-05"></a>

## FR-INS-05 — Update keeps the choices

> As an adopter, I want an update to keep my options, so that updating never changes how I work.

The system shall keep the state of every option across an update of the plugin.

| Attribute | Value |
| --- | --- |
| Rationale | An update that resets options turns parts on or off without the adopter knowing. |
| Source | Analysis 2026-10-14, approved by the maintainer |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-INS-05.1** — Given the adopter changed an option from its default, when the plugin is updated to a
  new release, then that option keeps the adopter's state.

<a id="fr-ins-06"></a>

## FR-INS-06 — Uninstall leaves nothing behind

> As an adopter, I want the uninstall to remove everything the plugin added, so that my harness is as it
> was before.

The system shall leave, after an uninstall that follows the install guide, no file, setting, or hook that
the plugin added, except the vault.

| Attribute | Value |
| --- | --- |
| Rationale | The vault is the adopter's data; everything else is the plugin's. Claude Code runs no plugin code on uninstall, so the steps that undo what the plugin wrote into the adopter's settings are the guide's. |
| Source | Analysis 2026-10-14, approved by the maintainer; change request [#31](https://github.com/ATNexusLab/tightship/issues/31) |
| Priority | Should |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0, changed in v1.6.0 |

**Acceptance criteria**

- **FR-INS-06.1** — Given the plugin was installed with every option on, when the adopter follows the
  install guide's uninstall steps, then the harness's user directory holds nothing the plugin added and
  the vault is unchanged.

<a id="fr-ins-07"></a>

## FR-INS-07 — Guided migration from the pre-plugin install

> As the maintainer, I want to be guided from the pre-plugin install to the plugin, so that I move without
> losing my personal settings or my vault.

The system shall guide an adopter with the pre-plugin install through removing the workflow pieces it
merged, keeping the personal settings and the vault.

| Attribute | Value |
| --- | --- |
| Rationale | With both installed, each piece loads twice. |
| Source | Maintainer, elicitation 2026-10-14 |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **FR-INS-07.1** — Given a machine with the baseline installed, when the adopter follows the migration
  and installs the plugin, then no skill, command, subagent, or hook loads twice in a session.
- **FR-INS-07.2** — Given the same machine, when the migration ends, then every personal setting and every
  vault note it had before is unchanged.

<a id="fr-ins-08"></a>

## FR-INS-08 — Install guide per harness

> As an adopter, I want an install guide for my harness, so that I install, configure, update, and remove
> the plugin without asking anyone.

The system shall provide, for each supported harness, a guide covering installation, the options, update,
uninstall, and migration.

| Attribute | Value |
| --- | --- |
| Rationale | Each harness's plugin commands differ. |
| Source | Analysis 2026-10-14, approved by the maintainer; changed by [#149](https://github.com/ATNexusLab/tightship/issues/149) |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0, changed in v4.0.0 |

**Acceptance criteria**

- **FR-INS-08.1** — Given a supported harness, when the adopter opens its guide, then it holds a section
  for each of the five subjects.

<a id="fr-ins-09"></a>

## FR-INS-09 — One installer for every harness

> As an adopter, I want one installer to set the workflow up in any harness it supports, so that no harness
> leaves me a step to do by hand.

The system shall install the plugin in every supported harness through the unified `install.sh` and
`install.ps1`, from the first release that ships that harness, including a harness whose own CLI has no
install command.

| Attribute | Value |
| --- | --- |
| Rationale | A harness the installer sends to the docs for a manual install is one the adopter sets up alone, and gets wrong. When the harness's CLI cannot install a plugin, the installer takes another route, such as extracting the plugin into the harness's local plugin folder. |
| Source | Maintainer, 2026-10-16 |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.1.0 |

**Acceptance criteria**

- **FR-INS-09.1** — Given a machine with a supported harness and without the workflow, when the adopter
  runs `install.sh` or `install.ps1` and picks that harness, then the plugin is installed in it with no
  step left to the adopter.
- **FR-INS-09.2** — Given the memory layer on and no vault from an earlier install, when the adopter presses
  Enter on the vault question, then the vault is `~/ai-memory`, and the installer offers to create it when the
  folder does not exist.
- **FR-INS-09.3** — Given the status line option on, when the installer finishes, then every harness it
  installed has tightship's status line in its settings, before the adopter opens a session.

<a id="fr-ins-10"></a>

## FR-INS-10 — The plugin keeps itself updated

> As an adopter, I want each new release of the workflow to reach my harness by itself, so that I never run
> an old version without knowing it.

The system shall install each new release of the plugin in every supported harness without a step from the
adopter, while the `auto_update` option is on, and tell the adopter in the next session that it did.

| Attribute | Value |
| --- | --- |
| Rationale | Only the installer brought a release, and a rerun of it left Claude Code on the old version. Cursor keeps a plugin added from a repository at the commit it was added at, and Antigravity CLI has no update command for a plugin outside its official catalog. |
| Source | Maintainer, 2026-10-23 |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v2.2.0 |

**Acceptance criteria**

- **FR-INS-10.1** — Given the `auto_update` option is on and a newer release is published, when the adopter
  starts sessions over the next day, then the plugin is updated to that release, and its options keep their
  state.
- **FR-INS-10.2** — Given the plugin was updated since the last session, when the next session starts, then
  the agent tells the adopter the version it came from and the version it is on, once.
- **FR-INS-10.3** — Given the `auto_update` option is off, when a newer release is published, then the plugin
  stays on its version.
- **FR-INS-10.4** — Given the downloaded release does not match the checksum its release published, when the
  update runs, then nothing changes in the plugin, and the next session tells the adopter the update was
  refused.

<a id="fr-ins-11"></a>

## FR-INS-11 — What the replaced plugins left is removed

> As an adopter, I want the plugins the workflow replaced removed with everything they left, so that no
> rule of theirs reaches my sessions beside the workflow's.

The system shall remove, when the installer installs the plugin and when a session starts, every plugin,
file, and setting the companion plugins left on the adopter's machine, and every older version of the
plugin that no session uses.

| Attribute | Value |
| --- | --- |
| Rationale | Version 1.2.0 installed the companions with the plugin, and [BR-05](../business-rules.md#br-05) now rules them out. Left in place, their rules load beside the contract, and the harness keeps every older version of the plugin on the disk. |
| Source | Maintainer, change request [#149](https://github.com/ATNexusLab/tightship/issues/149); the [spec of epic #140](../../../work/specs/own-the-companions/own-the-companions.md) |
| Priority | Must |
| Status | approved |
| Milestone | M3 |
| Since | v4.0.0 |

**Acceptance criteria**

- **FR-INS-11.1** — Given a harness where the plugin installed the companions, when the update reaches the
  plugin and a session starts, then the companions, their catalogs, caches, data folders, files, and
  settings entries are gone, and the session tells the adopter once which plugins it removed.
- **FR-INS-11.2** — Given a harness with companion leftovers, when the adopter runs the installer, then the
  leftovers are gone when it finishes.
- **FR-INS-11.3** — Given a machine with no leftover, when a session starts, then the session says nothing
  about them.
- **FR-INS-11.4** — Given a leftover that cannot be removed, when a session starts, then the session names
  it with the reason, every other leftover is removed, and the next session tries it again.
- **FR-INS-11.5** — Given a status line in the settings, when the leftovers are removed, then the
  adopter's own status line stays, and the companions' status line does not come back when the adopter
  later turns the plugin's status line off.
- **FR-INS-11.6** — Given an older version of the plugin on the disk, when a session starts, then that
  version is removed unless a session uses it, and the running version is untouched.
