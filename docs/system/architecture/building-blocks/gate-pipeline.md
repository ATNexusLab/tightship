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
cancels an in-progress run on the same ref when a new push arrives.

`rust.yml` runs rustfmt, clippy, `cargo check`, `cargo xtask build`, and the tests on Linux, macOS, and
Windows with fail-fast enabled when the Rust workspace, `plugin/installer/`, or `plugin/harnesses/` changes;
on Windows the steps run in Git Bash, as the plugin's hooks do, and extract `.zip` archives with PowerShell.
When only `plugin/content/` changes, it runs the build and the tests on Linux alone, since content is text
and builds the same on every system. cargo-nextest runs the tests: it takes them from every test binary at
once, where `cargo test` runs one binary at a time.

Each push to `develop` runs every gate of `rust.yml` on the three systems, whatever it changed (#248). That
run has two uses:

- **It fills the cache.** `Swatinem/rust-cache` stores the compiled dependencies, and not the workspace's own
  crates. GitHub lets a pull request read the cache of its own earlier runs, of its base branch, and of
  `main`, so `develop`'s is the one every pull request starts from. A pull request writes its own only when
  its dependencies or its toolchain differ. GitHub drops a cache nobody read for 7 days, and the next run
  writes it again.
- **It gives the release its checks.** The pull request from `develop` to `main` carries the same commit, so
  it shows those checks and `rust.yml` runs nothing in it. One from any other branch runs its gates.

`docs.yml` runs markdownlint on Linux when Markdown or the docs site changes, and the docs build
only when `docs/` or `zensical.toml` changes. `scan.yml` runs `cargo xtask scan` on Linux
at every pull request, since a secret can enter through any file, and reads the Linux cache of `rust.yml`
without writing one.
It is the automated half of
[NFR-FLEX-05](../../../product/requirements/non-functional/flexibility.md#nfr-flex-05); the release
checklist is the other. It then runs `tightship docs check`, since the docs drift from the code when either
one changes ([FR-SKL-13](../../../product/requirements/functional/skills.md#fr-skl-13)).

`rust.yml` installs gitleaks 8.30.1 for the scan's tests and cargo-nextest 0.9.155, each checked against the
sha256 pinned in the workflow, and writes `.identity-terms` from the repository
secret `IDENTITY_TERMS`, so a pull request from a fork stops at the identity scan. It clears `USER`, since the
runner's user name, `runner`, is no identity of the maintainer and is a word the content uses. `scan.yml`
checks gitleaks the same way and fetches every branch with the whole history.

**It never** writes to the repository: its token has `contents: read`.

**To change it safely:** the triggers, paths, systems, and steps are in the
[epic #8 spec](../../../specs/release-m1/release-the-plugin.md).
