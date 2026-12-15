# Sprint 3 — 2026-11-09 → 2026-11-15

**Goal:** An adopter installs from any shell on Windows, Linux, or macOS, reads everything the installer
prints, and ends with memory and the status line working with no manual step; the status line keeps
updating while the session is idle.
**Requirements baseline:** v3.0.0, v4.1.0 since #158 joined · change requests decided:
[#141](https://github.com/ATNexusLab/tightship/issues/141), approved;
[#140](https://github.com/ATNexusLab/tightship/issues/140) waits for its audit, an item of this sprint
**Milestones:** none; the items fix and extend what M1 to M3 shipped

The Project's `Sprint 5` iteration runs from 2026-11-09 to 2026-11-15. Sprints 3 and 4 of the Project ran
without a plan, so the iteration's number is ahead of the sprint's.

## Items, in dependency order

| Item | Why here |
| --- | --- |
| [#132](https://github.com/ATNexusLab/tightship/issues/132) Default the vault to `~/ai-memory` and apply Claude Code's status line at install | Both gaps leave the adopter a step to do after the installer, against FR-INS-09.1. |
| [#135](https://github.com/ATNexusLab/tightship/issues/135) Print text that reads correctly in any shell | The largest item: both installers, their tests per shell, the release checklist, and `docs/install/` with its pt-BR pages. It settles ASCII or UTF-8 with a fallback for the binary and the status line. After #132, which changes the same prompts. |
| [#133](https://github.com/ATNexusLab/tightship/issues/133) Keep the 7d gauge and refresh the status line while idle | The binary's status line; after #135, which may change the characters it prints. |
| [#139](https://github.com/ATNexusLab/tightship/issues/139) Configure the editor extensions bootstrap recommends | `content/` only. |
| [#136](https://github.com/ATNexusLab/tightship/issues/136) Keep only the physical data model diagram | `content/` only. |
| [#140](https://github.com/ATNexusLab/tightship/issues/140) Audit the companion plugins | The audit decides the change request: approved, it moves BR-04 and BR-05 through `/requirements`; rejected, it is closed with the reason. It also answers OQ-05, which the Codex spec needs. Approved: the audit became the [spec](../../../specs/own-the-companions/own-the-companions.md) of epic #140, and [#149](https://github.com/ATNexusLab/tightship/issues/149) brought it into the SRS as version 4.0.0, which answers OQ-05. |
| [#158](https://github.com/ATNexusLab/tightship/issues/158) Zed support and lean production artifacts | Pulled in on 2026-11-11, after the sprint started. `content/` and `docs/`, no Rust: the editor setup, the diagram export, a new skill, and a live check of every harness in Zed. Its [spec](../../../specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md) brought FR-SKL-07, FR-SKL-08, and NFR-FLEX-08 into the SRS as version 4.1.0. |

## Specs before code

Item #140 became an epic, with its [spec](../../../specs/own-the-companions/own-the-companions.md), and #158 is
one, with its [spec](../../../specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md). Every other item is one
delivery on its own branch. The Codex epic of M4 waits for nothing.

## Sprint result — 2026-11-16

Goal reached: every item is in Staging, merged into `develop`, and ships in the next release, which closes
them. Epic #140 went through its spec and its tasks, #149 to #153, and epic #158 through its tasks,
issues #156, #157, and #159.

Not done: the agent panel half of rule 5 of the
[Zed spec](../../../specs/zed-and-lean-artifacts/zed-and-lean-artifacts.md). No one could run a session in
Zed's agent panel yet, so #156 shipped the terminal half and the rest became
[#163](https://github.com/ATNexusLab/tightship/issues/163), which returns to Backlog. Sprint 4 takes it from
there.

No GitHub Milestone closes: the items carry none, and M3 was already closed. The sprint revealed no
requirement or architecture change beyond those #140 and #158 already made, versions 4.0.0 and 4.1.0 of the
SRS.
