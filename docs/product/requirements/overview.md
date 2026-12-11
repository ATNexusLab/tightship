# Overview

## Stakeholders

| Role | Who | Interest |
| --- | --- | --- |
| Maintainer | The author of the workflow, who reviews and merges every change to this repository | Edits each piece once, in this repository, and uses the same workflow in all four harnesses |
| Contributor | Anyone who opens an issue or a pull request on this repository | Proposes changes through `CONTRIBUTING.md` and runs the gates locally; the maintainer merges them |
| Adopter | Anyone who installs the plugin from this public repository, the maintainer included | Installs with the harness's own mechanism, chooses the options, and gets nothing of the maintainer's identity or data |
| Harness vendors | Anthropic, Cursor, Google, OpenAI | Define the plugin formats and limits the product must follow; not consulted |

## Operating environment

- **Operating systems:** macOS, Linux, and Windows without WSL.
- **Harnesses**, with the version observed on the maintainer's machine on 2026-10-14:

  | Harness | Version observed | Milestone |
  | --- | --- | --- |
  | Claude Code | 2.1.299 | M1 |
  | Cursor | command-line agent 2026.10.14; editor not installed | M2 |
  | Antigravity CLI | 1.4.0 (2026-10-16) | M3 |
  | Codex | 0.162.1 | M4 |

  The minimum supported version is 2.1.295 for Claude Code
  ([NFR-FLEX-01](non-functional/flexibility.md#nfr-flex-01)), 1.4.0 for Antigravity CLI
  ([NFR-FLEX-03](non-functional/flexibility.md#nfr-flex-03)), and 0.174.0 for Codex CLI
  ([NFR-FLEX-04](non-functional/flexibility.md#nfr-flex-04)). The Cursor minimums are listed in
  [NFR-FLEX-02](non-functional/flexibility.md#nfr-flex-02).
- **Adopter prerequisites:** a supported harness at or above its minimum version (Claude Code 2.1.295,
  Cursor 3.25.6 / `agent` 2026.10.14, Antigravity CLI 1.4.0, or Codex CLI 0.174.0); nothing else on macOS
  and Linux. On Windows, Git for Windows for Claude Code so its hooks run under Git Bash (Antigravity CLI
  and Codex run native launchers). The vault is a git repository, so the memory option needs git on every
  system ([ADR 0001](../../decisions/0001-rust-build-and-tokenized-canonical-content.md)).

## Constraints

- The plugin connects only to the git remote of the adopter's vault, to GitHub Releases when auto-update
  is on ([ADR 0003](../../decisions/0003-the-plugin-updates-itself-from-github-releases.md)), and to the
  adopter's authenticated Codex session on an explicit verifier dispatch (whose dedicated shell has
  networking disabled). It writes only to the vault, the harness's persistent plugin data folder, the
  session's environment file, and the harness's settings file for the status line, with consent
  ([ADR 0001](../../decisions/0001-rust-build-and-tokenized-canonical-content.md)).
- Each harness's plugin limits are read in its own documentation and checked against the installed version
  by that harness's spec.

## Assumptions and dependencies

- **Baseline of the pre-plugin workflow:** commit `1f41699` (2026-10-14) of the maintainer's private
  configuration repository. It holds the contract, 13 skills, 9 commands, the verifier, the memory
  script, the status line, and the vault template. Every parity requirement refers to it.
- Each harness keeps the plugin format its documentation describes on the day its milestone starts.
- An adopter can reach this public repository.
