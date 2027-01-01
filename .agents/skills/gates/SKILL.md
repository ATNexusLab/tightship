---
name: gates
description: Use to pick the gates of a change, to run them all at the end of a delivery, or when CI fails — every gate of this repository as its exact command, cheapest first, its prerequisites, and what CI runs.
---

# Gates

## Prerequisites

- The toolchain is pinned in `rust-toolchain.toml`; `rustup` installs it on the first `cargo` call.
- gitleaks 8.30.1 on the `PATH`, for `cargo xtask scan` and `cargo test --workspace`.
- PowerShell 7 (`pwsh`) on the `PATH`, for the installers' tests; the GitHub runners ship it. The tests drop
  every `PATH` folder that holds `agy`, `claude`, `codex`, or `cursor-agent`, so a `pwsh` next to one of
  them, as Homebrew puts `codex` and `pwsh` in `/opt/homebrew/bin`, needs a link in a folder of its own.
- No `TIGHTSHIP_VAULT` in the environment: a tightship session exports it, and the Codex installer tests then
  read the real vault. Run them with `env -u TIGHTSHIP_VAULT cargo test --workspace`.
- No `.DS_Store` under `plugin/content/` or a harness's `content/`: `cargo xtask build` reads the folder, not
  git, and rejects it.
- `.identity-terms` at the root of the clone, ignored by git: one line per name, email address, user name,
  and handle of the maintainer.

## Gates, cheapest first

While building, run the gates that cover what changed, and only the tests of that part, such as
`cargo test -p xtask --test contract`. Run every gate once, at the end, and one again only when something it
covers changed since.

| Gate | Command | Covers |
| --- | --- | --- |
| Static analysis | `npx markdownlint-cli2@0.23.3` | Every `.md` git does not ignore, configured in `.markdownlint-cli2.jsonc` |
| Static analysis | `cargo clippy --workspace --all-targets -- -D warnings` | The Rust workspace |
| Static analysis | `cargo xtask scan` | gitleaks over every commit of every branch, and no tracked vault note |
| Static analysis | `cargo run -q -p tightship -- docs check` | Links, references, `covers`, and markers in `docs/`, against the code |
| Type checking | `cargo check --workspace --all-targets` | The Rust workspace |
| Formatting | `cargo fmt --all --check` | rustfmt defaults |
| Build | `uvx zensical==0.0.70 build` | The docs site into `site/`, configured in `zensical.toml` |
| Build | `cargo xtask build` | The plugins, with the `tightship` binary for this machine, into `dist/claude-code/`, `dist/cursor/`, `dist/antigravity-cli/`, and `dist/codex/`, and the installers into `dist/install.sh` and `dist/install.ps1` |
| Tests | `cargo test --workspace` | The build's, the package's, the scan's, the installers', and the binary's scenarios, over fixtures in a temporary folder, each installer scenario against both `install.sh` and `install.ps1` |

## Run

| What | Command |
| --- | --- |
| The docs | `uvx zensical==0.0.70 serve --open`, at `http://localhost:8000` |
| A built plugin | The `session-check` skill |

## CI

At each pull request into `develop` or `main`, `.github/workflows/` runs only the gates its files call
for: `rust.yml` the Rust gates on `ubuntu-latest`, `macos-latest`, and `windows-latest` (in Git Bash)
when the workspace, `plugin/harnesses/`, or `plugin/installer/` changes, and only the build and the tests
on Linux when `plugin/content/` alone changes; `docs.yml` markdownlint on Linux when Markdown changes,
plus the docs build when `docs/` or `zensical.toml` changes; `scan.yml` the scan and the docs check on
Linux every time. Each reads the pull request's files from the GitHub API to pick its jobs and steps.

Each push to `develop` runs every gate of `rust.yml` on the three systems. It fills the dependency cache the
pull requests start from, and its checks are the ones the pull request from `develop` to `main` shows, where
`rust.yml` runs nothing.

CI runs the tests with `cargo nextest run --workspace`, which is faster than `cargo test --workspace` and runs
the same tests; either one is the gate on your machine.

`rust.yml` writes `.identity-terms` from the repository secret `IDENTITY_TERMS`, so a change to the file is
copied there with `gh secret set IDENTITY_TERMS < .identity-terms`. It clears `USER`: the build counts the
system's user name as an identity term, and a runner's, `runner`, is a word the content uses.
