---
covers:
  - .github/workflows/rust.yml
  - .github/workflows/docs.yml
  - .github/workflows/scan.yml
  - .agents/skills/gates/SKILL.md
---

# Gate pipeline

**Lives in:** `.github/workflows/rust.yml`, `docs.yml`, and `scan.yml` · **Technology:** GitHub Actions ·
**Milestone:** M1, epic #8

Runs the gates of the `gates` project skill, `.agents/skills/gates/SKILL.md`, at each pull request into
`develop` or `main`, each workflow only when the pull request touches its paths, and within it only the
steps those paths affect: a first step reads the pull request's files from the GitHub API. Each workflow
cancels an in-progress run on the same ref when a new push arrives, and the Rust jobs cache Cargo
dependencies with `Swatinem/rust-cache`. `rust.yml` runs rustfmt, clippy, `cargo check`,
`cargo xtask build`, and `cargo test --workspace` on Linux, macOS, and Windows with fail-fast enabled when
the Rust workspace, `plugin/installer/`, or `plugin/harnesses/` changes; on Windows the steps run in
Git Bash, as the plugin's hooks do, and extract `.zip` archives with PowerShell. When only `plugin/content/`
changes, it runs the build and the tests on Linux alone, since content is text and builds the same on every
system. `docs.yml` runs markdownlint on Linux when Markdown or the docs site changes, and the docs build
only when `docs/` or `zensical.toml` changes. `scan.yml` runs `cargo xtask scan` on Linux
at every pull request, since a secret can enter through any file.
It is the automated half of
[NFR-FLEX-05](../../../product/requirements/non-functional/flexibility.md#nfr-flex-05); the release
checklist is the other. It then runs `tightship docs check`, since the docs drift from the code when either
one changes ([FR-SKL-13](../../../product/requirements/functional/skills.md#fr-skl-13)).

`rust.yml` installs gitleaks 8.30.1 for the scan's tests, checked against the sha256 pinned in the
workflow, and writes `.identity-terms` from the repository
secret `IDENTITY_TERMS`, so a pull request from a fork stops at the identity scan. It clears `USER`, since the
runner's user name, `runner`, is no identity of the maintainer and is a word the content uses. `scan.yml`
checks gitleaks the same way and fetches every branch with the whole history.

**It never** writes to the repository: its token has `contents: read`.

**To change it safely:** the triggers, paths, systems, and steps are in the
[epic #8 spec](../../../specs/release-m1/release-the-plugin.md).
