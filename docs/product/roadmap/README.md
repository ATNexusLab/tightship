# Roadmap

Live status: the [GitHub Project](https://github.com/orgs/ATNexusLab/projects/16) and the
[milestones](https://github.com/ATNexusLab/tightship/milestones).

**Product Goal:** the workflow runs as a native plugin in every harness the SRS names, built from one
canonical source.

## M1 — Claude Code

The workflow installs and runs as a native Claude Code plugin, built from the canonical source.
GitHub Milestone: [M1 — Claude Code](https://github.com/ATNexusLab/tightship/milestone/1).

| Epic | Issue | Covers |
| --- | --- | --- |
| Canonical source and build | [#1](https://github.com/ATNexusLab/tightship/issues/1) | NFR-MNT-01, NFR-FLEX-06, NFR-SEC-01, NFR-SEC-02, BR-02, BR-03, FR-SKL-03 |
| Install with skills, commands and verifier | [#2](https://github.com/ATNexusLab/tightship/issues/2) | FR-INS-01, FR-INS-02, FR-SKL-01, FR-SKL-02, FR-VER-01, FR-VER-02, BR-04 |
| Options | [#3](https://github.com/ATNexusLab/tightship/issues/3) | FR-INS-03, FR-INS-04, FR-INS-05, FR-INS-06 |
| Contract | [#4](https://github.com/ATNexusLab/tightship/issues/4) | FR-CTR-01, FR-CTR-02, FR-CTR-03, FR-CTR-04, BR-05 |
| Memory | [#5](https://github.com/ATNexusLab/tightship/issues/5) | FR-MEM-01 to FR-MEM-05, FR-MEM-08 to FR-MEM-11, NFR-REL-01, NFR-PERF-01, NFR-PERF-02 |
| Handoff | [#6](https://github.com/ATNexusLab/tightship/issues/6) | FR-MEM-06, FR-MEM-07 |
| Status line | [#7](https://github.com/ATNexusLab/tightship/issues/7) | FR-STL-01, FR-STL-02, FR-STL-03 |
| Release M1 | [#8](https://github.com/ATNexusLab/tightship/issues/8) | FR-INS-07, FR-INS-08, FR-CTR-05, NFR-FLEX-01, NFR-FLEX-05, BR-01 |

Epic #1's [spec](../../specs/canonical-source-and-build/build-the-plugin.md) carries the M1 ADR,
[ADR 0001](../../decisions/0001-rust-build-and-tokenized-canonical-content.md), which settles the stack and the
architecture. Options (#3) comes before Contract (#4) because turning the contract off needs the option
mechanism.

## M2 — Cursor

The workflow installs and runs as a native Cursor plugin, in the editor and in the command-line agent.
GitHub Milestone: [M2 — Cursor](https://github.com/ATNexusLab/tightship/milestone/2).
Released in [v1.1.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.1.0) on 2026-10-16.

| Epic | Issue | Covers |
| --- | --- | --- |
| Cursor plugin | [#58](https://github.com/ATNexusLab/tightship/issues/58) | NFR-FLEX-02, NFR-FLEX-07, NFR-COMP-01 |

One epic carries the whole harness, its release included: the canonical content, the build, and the binary
already exist, and the spec settles what Cursor can and cannot do (OQ-04 to OQ-08). The vault location with `~`
(FR-MEM-09.2) is delivered in this milestone, outside any epic, by
[#60](https://github.com/ATNexusLab/tightship/issues/60). It reaches every harness through the `tightship` binary.

## M3 — Antigravity CLI

The workflow installs and runs as a native Antigravity CLI plugin.
GitHub Milestone: [M3 — Antigravity CLI](https://github.com/ATNexusLab/tightship/milestone/3).
Released in [v1.1.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.1.0) on 2026-10-16.

| Epic | Issue | Covers |
| --- | --- | --- |
| Antigravity CLI plugin | [#59](https://github.com/ATNexusLab/tightship/issues/59) | NFR-FLEX-03, FR-INS-09 |
| Curate the vault and the contract | [#120](https://github.com/ATNexusLab/tightship/issues/120) | FR-CTR-06, FR-CTR-07, FR-SKL-04, FR-SKL-05, FR-MEM-12, FR-MEM-13, NFR-PERF-03 |
| Own the companions | [#140](https://github.com/ATNexusLab/tightship/issues/140) | FR-CTR-08, FR-CTR-09, FR-SKL-06, FR-INS-11, BR-05 |
| Zed and lean production artifacts | [#158](https://github.com/ATNexusLab/tightship/issues/158) | FR-SKL-07, FR-SKL-08, NFR-FLEX-08 |
| Support every surface of each harness | [#134](https://github.com/ATNexusLab/tightship/issues/134) | NFR-FLEX-09 |

By [BR-01](../requirements/business-rules.md#br-01), it is built alongside M2 and never released before
it.

Epic #120 and the auto-update of FR-INS-10 shipped after it, in
[v1.2.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.2.0), for every harness of M1 to M3.
FR-INS-10 has no epic: [#128](https://github.com/ATNexusLab/tightship/pull/128) delivered it. Epic #140
shipped in [v1.3.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.3.0) on 2026-11-16, and
[v1.4.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.4.0) followed on 2026-11-17.

## M4 — Codex

The workflow installs and runs as a native Codex plugin.
GitHub Milestone: [M4 — Codex](https://github.com/ATNexusLab/tightship/milestone/4).
Released in [v1.5.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.5.0) on 2026-12-05;
[v1.6.0](https://github.com/ATNexusLab/tightship/releases/tag/v1.6.0) followed on 2026-12-11 with lean
session context, vault curation, and subscription billing.

| Epic | Issue | Covers |
| --- | --- | --- |
| Codex plugin | [#142](https://github.com/ATNexusLab/tightship/issues/142) | NFR-FLEX-04 |
| Docs structure and client docs | [#138](https://github.com/ATNexusLab/tightship/issues/138) | FR-SKL-09, FR-SKL-10 |
| Export the docs, whole or by page | [#162](https://github.com/ATNexusLab/tightship/issues/162) | FR-SKL-11 |
| Keep the docs in step with the code | [#160](https://github.com/ATNexusLab/tightship/issues/160) | FR-SKL-12, FR-SKL-13 |
| Estimate sprints from their own history | [#161](https://github.com/ATNexusLab/tightship/issues/161) | FR-SKL-14 |

One epic carries the whole harness, as in M2 and M3. Its spec settles OQ-04, OQ-06, and OQ-08. The
[spec of epic #140](../../specs/own-the-companions/own-the-companions.md) answered OQ-05: no harness installs
a companion plugin, Codex included.

Epic #138 and issues #160, #161, and #162 are not part of the harness: they ride on M4 because M4 is
the open milestone, and they ship in the same release.

<a id="m5-docs-for-every-reader"></a>

## M5 — Docs for every reader

Each reader of a project gets docs of their own, ready to send when they leave the project, and the bootstrap
updates one area at a time. It ships as v2.0.0, since the previous docs structure is no longer recognized.
GitHub Milestone: [M5 — Docs for every reader](https://github.com/ATNexusLab/tightship/milestone/5).
[Spec](../../specs/docs-for-every-reader/docs-for-every-reader.md).

| Epic | Issue | Covers |
| --- | --- | --- |
| Docs for every reader | [#202](https://github.com/ATNexusLab/tightship/issues/202) | FR-SKL-07, FR-SKL-09, FR-SKL-11 to FR-SKL-19 |

## Requirement coverage

Every approved requirement of M1 to M4 maps to exactly one epic, or to one issue with no epic.

| Requirement | Epic | Milestone |
| --- | --- | --- |
| FR-CTR-01 | #4 | M1 |
| FR-CTR-02 | #4 | M1 |
| FR-CTR-03 | #4 | M1 |
| FR-CTR-04 | #4, retired in 2.0.0 | M1 |
| FR-CTR-05 | #8 | M1 |
| FR-CTR-06 | #120 | M3 |
| FR-CTR-07 | #120 | M3 |
| FR-CTR-08 | #140 | M3 |
| FR-CTR-09 | #140 | M3 |
| FR-CTR-10 | #213 | — |
| FR-CTR-11 | #218 | — |
| FR-CTR-12 | #226 | — |
| FR-CTR-13 | #219 | — |
| FR-CTR-14 | #233 | — |
| FR-CTR-15 | #234 | — |
| FR-SKL-01 | #2 | M1 |
| FR-SKL-02 | #2 | M1 |
| FR-SKL-03 | #1 | M1 |
| FR-SKL-04 | #120, #234 | M3 |
| FR-SKL-05 | #120 | M3 |
| FR-SKL-06 | #140 | M3 |
| FR-SKL-07 | #158, and #202 since 5.0.0 | M3, M5 |
| FR-SKL-08 | #158 | M3 |
| FR-SKL-09 | #138, #202 since 5.0.0, and #213 since 6.0.0 | M4, M5 |
| FR-SKL-10 | #138, retired in 5.0.0 | M4 |
| FR-SKL-11 | #162, and #202 since 5.0.0 | M4, M5 |
| FR-SKL-12 | #160, and #202 since 5.0.0 | M4, M5 |
| FR-SKL-13 | #160, and #202 since 5.0.0 | M4, M5 |
| FR-SKL-14 | #161, and #202 since 5.0.0 | M4, M5 |
| FR-SKL-15 | #202, and #213 since 6.0.0 | M5 |
| FR-SKL-16 | #202 | M5 |
| FR-SKL-17 | #202 | M5 |
| FR-SKL-18 | #202 | M5 |
| FR-SKL-19 | #202, and #213 since 6.0.0 | M5 |
| FR-SKL-20 | #213 | — |
| FR-SKL-21 | #213 | — |
| FR-SKL-22 | #213 | — |
| FR-SKL-29 | #233, #234 | — |
| FR-SKL-30 | #242, #234 | — |
| FR-SKL-31 | #234 | — |
| FR-SKL-32 | #236 | — |
| FR-SKL-33 | #236 | — |
| FR-SKL-34 | #237 | — |
| FR-SKL-35 | #238 | — |
| FR-SKL-36 | #239 | — |
| FR-SKL-37 | #240 | — |
| FR-SKL-38 | #241 | — |
| FR-VER-01 | #2 | M1 |
| FR-VER-02 | #2 | M1 |
| FR-MEM-01 | #5 | M1 |
| FR-MEM-02 | #5 | M1 |
| FR-MEM-03 | #5 | M1 |
| FR-MEM-04 | #5 | M1 |
| FR-MEM-05 | #5 | M1 |
| FR-MEM-06 | #6 | M1 |
| FR-MEM-07 | #6 | M1 |
| FR-MEM-08 | #5 | M1 |
| FR-MEM-09 | #5, and #60 for FR-MEM-09.2 | M1, M2 |
| FR-MEM-10 | #5 | M1 |
| FR-MEM-11 | #5 | M1 |
| FR-MEM-12 | #120 | M3 |
| FR-MEM-13 | #120 | M3 |
| FR-STL-01 | #7 | M1 |
| FR-STL-02 | #7 | M1 |
| FR-STL-03 | #7 | M1 |
| FR-INS-01 | #2 | M1 |
| FR-INS-02 | #2, retired in 4.0.0 | M1 |
| FR-INS-03 | #3 | M1 |
| FR-INS-04 | #3 | M1 |
| FR-INS-05 | #3 | M1 |
| FR-INS-06 | #3 | M1 |
| FR-INS-07 | #8 | M1 |
| FR-INS-08 | #8 | M1 |
| FR-INS-09 | #59 | M3 |
| FR-INS-10 | none: delivered by #128 | M3 |
| FR-INS-11 | #140 | M3 |
| NFR-FLEX-01 | #8 | M1 |
| NFR-FLEX-02 | #58 | M2 |
| NFR-FLEX-03 | #59 | M3 |
| NFR-FLEX-04 | #142 | M4 |
| NFR-FLEX-05 | #8 | M1 |
| NFR-FLEX-06 | #1 | M1 |
| NFR-FLEX-07 | #58 | M2 |
| NFR-FLEX-08 | #158 | M3 |
| NFR-FLEX-09 | #134 | M3 |
| NFR-COMP-01 | #58 | M2 |
| NFR-SEC-01 | #1 | M1 |
| NFR-SEC-02 | #1 | M1 |
| NFR-MNT-01 | #1 | M1 |
| NFR-REL-01 | #5 | M1 |
| NFR-PERF-01 | #5 | M1 |
| NFR-PERF-02 | #5 | M1 |
| NFR-PERF-03 | #120 | M3 |
| BR-01 | #8 | M1 |
| BR-02 | #1 | M1 |
| BR-03 | #1 | M1 |
| BR-04 | #2, retired in 4.0.0 | M1 |
| BR-05 | #4, and #140 since 4.0.0 | M1, M3 |

## Sprints

Velocity and estimate misses: [estimation.md](estimation.md).

- [Sprint 1](sprints/sprint-01.md) — M1, from the canonical source to the release on the three systems
- [Sprint 2](sprints/sprint-02.md) — Cursor and Antigravity CLI, the vault location with `~`, a status fix
- [Sprint 3](sprints/sprint-03.md) — the installer in any shell with no step left, a live status line, the
  companions' audit
- [Sprint 4](sprints/sprint-04.md) — v1.3.0, the Codex plugin, every surface of each harness, and the docs
  standards, drift check, export, and estimates
