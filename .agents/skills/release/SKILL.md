---
name: release
description: Use when cutting a release of the plugins — the tag, what release.yml builds and publishes, the commands it runs, and the checklist that homologates `develop` before it.
---

# Release

A release is cut only when the maintainer asks for it. It starts from the version set in `Cargo.toml` and
`develop` merged into `main` as a merge commit.

Every push to `main` runs `release.yml`: its first job tags the commit `v<version>`, `<version>` read from
`Cargo.toml`, and stops there when that version already has a release. Then it builds the binary for the
four platforms, then the two commands below, and publishes the zips, catalogs, and installers as the
latest release. It is the only workflow with
`contents: write`, on its tag and pack jobs. Once the variable `SIGNPATH_ORGANIZATION_ID` exists, the
Windows build waits up to an hour for the maintainer to approve the SignPath signing request, and ships
`tightship.exe` unsigned, with a line in the release notes, when it is not approved in time.

| Command | Does |
| --- | --- |
| `cargo xtask build --binaries <folder>` | The plugins with the four prebuilt binaries of `<folder>`, as `macos/tightship`, `linux-x64/tightship`, `linux-arm64/tightship`, and `windows-x64/tightship.exe`, nothing compiled |
| `cargo xtask package <tag>` | Packs the plugins into `dist/tightship-claude-code.zip`, `dist/tightship-antigravity-cli.zip`, `dist/tightship-cursor.zip`, and `dist/tightship-codex.zip`, writes `dist/marketplace.json`, `dist/cursor-marketplace.json`, and `dist/latest.json`, and writes `dist/install.sh` and `dist/install.ps1` with the tag and the Antigravity CLI, Cursor, and Codex zips' `sha256` |

`develop` is merged into `main` only when every row of
[the release checklist](../../../docs/guides/release/checklist.md) passes on a build of `develop` on macOS, Linux,
and Windows: the merge is the promotion. The Rust gates do not run again in that pull request: wait for
the ones the last push to `develop` started, which it shows, to pass.
