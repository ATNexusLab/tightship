# Permissions

Who starts or carries out each capability of the plugin, grouped by functional area.

## Contract

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Load the working contract at session start | [FR-CTR-01](functional/contract.md#fr-ctr-01) | — | — | When enabled | — |
| Turn the working contract on or off | [FR-CTR-02](functional/contract.md#fr-ctr-02) | Yes | — | — | — |
| Omit rules for disabled options | [FR-CTR-03](functional/contract.md#fr-ctr-03) | — | — | Automatic | — |
| Read what changes without the contract | [FR-CTR-05](functional/contract.md#fr-ctr-05) | Yes | — | — | — |
| Override a convention for the session | [FR-CTR-06](functional/contract.md#fr-ctr-06) | Yes | — | — | — |
| Apply hard lines, code, reply, and language rules | [FR-CTR-07](functional/contract.md#fr-ctr-07), [FR-CTR-08](functional/contract.md#fr-ctr-08), [FR-CTR-10](functional/contract.md#fr-ctr-10) | — | When enabled | — | — |
| Commit, push, or open a pull request | [FR-CTR-11](functional/contract.md#fr-ctr-11) | Requests | On request | — | — |
| Request a codebase map on demand | [FR-CTR-09](functional/contract.md#fr-ctr-09) | Yes | On request | — | — |

## Skills and commands

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Load a workflow skill on demand | [FR-SKL-01](functional/skills.md#fr-skl-01) | — | Yes | — | — |
| Invoke a workflow command | [FR-SKL-02](functional/skills.md#fr-skl-02) | Yes | Except those only the adopter starts | — | — |
| Resolve cross-piece references | [FR-SKL-03](functional/skills.md#fr-skl-03) | — | Automatic | — | — |
| Bootstrap or update repository areas | [FR-SKL-04](functional/skills.md#fr-skl-04), [FR-SKL-05](functional/skills.md#fr-skl-05), [FR-SKL-07](functional/skills.md#fr-skl-07), [FR-SKL-19](functional/skills.md#fr-skl-19) | Starts | On approval | — | — |
| Edit prose and check production artifacts | [FR-SKL-06](functional/skills.md#fr-skl-06), [FR-SKL-08](functional/skills.md#fr-skl-08) | — | Yes | — | — |
| Write or realign the docs that describe what exists | [FR-SKL-20](functional/skills.md#fr-skl-20) | Starts | Starts in a delivery; writes on approval | — | — |
| Name the next step and check what a command needs | [FR-SKL-21](functional/skills.md#fr-skl-21), [FR-SKL-22](functional/skills.md#fr-skl-22) | — | Automatic | — | — |
| Write docs by reader and pick diagrams | [FR-SKL-09](functional/skills.md#fr-skl-09), [FR-SKL-15](functional/skills.md#fr-skl-15), [FR-SKL-16](functional/skills.md#fr-skl-16), [FR-SKL-17](functional/skills.md#fr-skl-17) | Approves | Yes | — | — |
| Export docs site pages to PDF | [FR-SKL-11](functional/skills.md#fr-skl-11) | Yes | — | — | — |
| Run closeout and docs drift check | [FR-SKL-12](functional/skills.md#fr-skl-12), [FR-SKL-13](functional/skills.md#fr-skl-13) | Yes | Yes | — | — |
| Plan and close an estimated sprint | [FR-SKL-14](functional/skills.md#fr-skl-14) | Starts | On approval | — | — |
| Export presentation docs to PDF, Word, or slides | [FR-SKL-18](functional/skills.md#fr-skl-18) | Starts | On approval | — | — |

## Verifier

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Dispatch the verifier on a claim | [FR-VER-01](functional/verifier.md#fr-ver-01) | Approves | On approval | — | — |
| Inspect and test in a private copy only | [FR-VER-02](functional/verifier.md#fr-ver-02) | — | Read-only | — | — |

## Memory

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Load pinned notes and debts at session start | [FR-MEM-01](functional/memory.md#fr-mem-01) | — | — | When enabled | — |
| Prompt for a memory checkpoint | [FR-MEM-02](functional/memory.md#fr-mem-02) | — | — | When enabled | — |
| Search vault notes | [FR-MEM-03](functional/memory.md#fr-mem-03) | Yes | When enabled | — | — |
| Write a vault note | [FR-MEM-04](functional/memory.md#fr-mem-04) | Yes | When enabled | — | — |
| Lint the vault | [FR-MEM-05](functional/memory.md#fr-mem-05) | Yes | When enabled | — | — |
| Release or claim a session handoff | [FR-MEM-06](functional/memory.md#fr-mem-06), [FR-MEM-07](functional/memory.md#fr-mem-07) | Starts | On approval | — | — |
| Create a vault and choose its location | [FR-MEM-08](functional/memory.md#fr-mem-08), [FR-MEM-09](functional/memory.md#fr-mem-09) | Yes | — | — | — |
| Turn memory on or off | [FR-MEM-10](functional/memory.md#fr-mem-10) | Yes | — | — | — |
| Sync the vault with its git remote | [FR-MEM-11](functional/memory.md#fr-mem-11) | Starts | When enabled | — | — |
| Expire unrevised notes | [FR-MEM-12](functional/memory.md#fr-mem-12) | Yes | When enabled | — | — |
| Update vault rules to match the plugin | [FR-MEM-13](functional/memory.md#fr-mem-13) | — | — | Automatic | — |

## Status line

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Enable or disable the status line | [FR-STL-01](functional/status-line.md#fr-stl-01), [FR-STL-03](functional/status-line.md#fr-stl-03) | Yes | — | — | — |
| Modify harness status-line settings | [FR-STL-02](functional/status-line.md#fr-stl-02) | Consents | — | On consent | — |
| Render status-line segments | [FR-STL-01](functional/status-line.md#fr-stl-01) | — | — | When enabled | — |

## Installation

| Action | Requirement | Adopter | Agent | Harness | Maintainer |
| --- | --- | --- | --- | --- | --- |
| Install, configure, update, or uninstall the plugin | [FR-INS-01](functional/install.md#fr-ins-01), [FR-INS-03](functional/install.md#fr-ins-03), [FR-INS-04](functional/install.md#fr-ins-04), [FR-INS-05](functional/install.md#fr-ins-05), [FR-INS-06](functional/install.md#fr-ins-06), [FR-INS-09](functional/install.md#fr-ins-09) | Yes | — | — | — |
| Migrate from the pre-plugin install | [FR-INS-07](functional/install.md#fr-ins-07) | Yes | — | — | Yes |
| Follow the harness install guide | [FR-INS-08](functional/install.md#fr-ins-08) | Yes | — | — | — |
| Auto-update from GitHub Releases | [FR-INS-10](functional/install.md#fr-ins-10) | Configures | — | When enabled | Publishes |
| Remove files left by replaced plugins | [FR-INS-11](functional/install.md#fr-ins-11) | Yes | — | — | — |
