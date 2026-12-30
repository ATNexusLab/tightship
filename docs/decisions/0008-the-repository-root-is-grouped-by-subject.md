# 0008. The repository root is grouped into plugin/, crates/, and docs/

- Status: accepted
- Date: 2026-12-22

## Context

[ADR 0001](0001-rust-build-and-tokenized-canonical-content.md) and
[ADR 0002](0002-tightship-binary-modules-and-dependencies.md) put every part of the repository at its root. The
root then listed six folders of three subjects side by side: the plugin (`content/`, `harnesses/`, and
`installer/`), the Rust crates (`tightship/` and `xtask/`), and the documentation.

ADR 0002 turned down a `crates/` folder because it "only pays off with three or more crates". That weighed the
folder as a way to organize many crates. Here it separates the Rust code from what the plugin is made of, and
two crates are enough for that.

Two things limit the layout:

- A harness's folder name is also the name of `dist/<harness>/` and of the release archive the installers
  download, such as `tightship-codex.zip`.
- Cargo, GitHub, and the harnesses look for some files only at the root: `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml`, `.cargo/`, `.github/`, `.claude/`, `.claude-plugin/`, `.cursor-plugin/`, `.agents/`,
  and `AGENTS.md`.

## Decision

**The root groups the repository by subject:**

```text
plugin/
  content/       the canonical pieces
  harnesses/     one folder per harness
  installer/     the neutral core of install.sh and install.ps1
crates/
  tightship/     the binary the plugin ships
  xtask/         the build
docs/
```

This amends the paths of ADR 0001 and ADR 0002, and only the paths. What each folder holds, the names of the
harness folders, and everything the build writes to `dist/` stay the same.

Those two records, the specs, the sprints, and the published changelog entries keep the paths of their date.
This table translates them:

| Path in an earlier record | Path now |
| --- | --- |
| `content/` | `plugin/content/` |
| `harnesses/` | `plugin/harnesses/` |
| `installer/` | `plugin/installer/` |
| `tightship/` | `crates/tightship/` |
| `xtask/` | `crates/xtask/` |

## Consequences

- A new contributor finds the plugin, its code, and its docs in three folders.
- Each pattern in `covers` and each path filter in CI is one folder longer.
- `tightship docs check` took the program a doc's command runs from the first folder of `covers`, which is now
  `crates`. It also reads the folder below, so it still checks the subcommands the docs name, here and in any
  adopter's repository with this layout.
- Someone who reads an old spec needs the table above to find a file.

## Alternatives considered

- **Moving only the crates.** Rejected: it leaves the plugin's three folders loose at the root.
- **One root folder per harness.** Rejected: it splits each harness in two, or forces the archive names apart
  from the folder names.
- **Rewriting the old records with the new paths.** Rejected: they say what was decided on their date, and the
  table is enough to follow them.
