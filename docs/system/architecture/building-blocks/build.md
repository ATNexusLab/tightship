---
covers:
  - crates/xtask/**
---

# Build

**Lives in:** `crates/xtask/` · **Technology:** Rust, run as `cargo xtask` ·
**Milestone:** M1, epics #1, #4, #5, #6, and #8; M2, epic #58; M3, epic #59; M4, epic #142

The maintainer's tool. It never runs on an adopter's machine.

| Command | Does |
| --- | --- |
| `cargo xtask build` | Reads the content and every harness definition in `plugin/harnesses/`, applies each harness's [overrides](../concepts/overrides.md) (#222), checks every token, option token, literal reference, harness term, and front matter across all harnesses, renders `dist/claude-code/`, `dist/cursor/`, `dist/antigravity-cli/`, and `dist/codex/`, packs the [contract](../concepts/contract.md) within each harness's limit and 8,000 characters total, compiles the [tightship binary](tightship-binary.md) for the host machine with home paths remapped, assembles `dist/install.sh` and `dist/install.ps1`, and scans every plugin and installer for the maintainer's identity |
| `cargo xtask build --binaries <folder>` | The same, with the four prebuilt binaries of `<folder>` in place of the compile step, for the release pipeline (M1, #8) |
| `cargo xtask package <tag>` | Packs `dist/claude-code/`, `dist/cursor/`, `dist/antigravity-cli/`, and `dist/codex/` into their release zips with fixed file modes, writes `dist/marketplace.json`, `dist/cursor-marketplace.json`, and `dist/latest.json`, and stamps the tag and zip `sha256` values into `dist/install.sh` and `dist/install.ps1` |
| `cargo xtask scan` | Runs gitleaks over the whole history and looks for vault notes in the working tree |

The code is split by command: `crates/xtask/src/build/`, `crates/xtask/src/package.rs`, and
`crates/xtask/src/scan/`, with `diagnostics.rs`, `files.rs`, `git.rs`, and `workspace.rs` shared at the root
([ADR 0002](../../../decisions/0002-tightship-binary-modules-and-dependencies.md)). Inside `build/`, `check/`
reads and checks the input, `render/` lays out the plugin every harness shares, and `harnesses/` holds what
each harness adds to it.

**It never** writes outside `dist/`, and never leaves a half-written plugin behind: it writes into a
temporary folder and renames it only when every check passed.

**To change it safely:** the rules of an override are in [overrides](../concepts/overrides.md). Every other rule,
error code, and message is in the
[epic #1 spec](../../../specs/canonical-source-and-build/build-the-plugin.md) and the
[epic #59 spec](../../../specs/antigravity-cli-plugin/antigravity-cli-plugin.md), and the tests
in `crates/xtask/` lock them.
