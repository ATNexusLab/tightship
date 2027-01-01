# Building blocks

What the system is made of, from
[ADR 0001](../../../decisions/0001-rust-build-and-tokenized-canonical-content.md). Each block belongs to
the milestones and epics in its row.

![C4 containers](../diagrams/containers.drawio.svg)

| Block | Technology | Responsibility | Talks to | Milestone | Link |
| --- | --- | --- | --- | --- | --- |
| Canonical content | Markdown + TOML | The one authored copy of every skill, command, subagent, the contract, and the vault template | Read by the build; the template is embedded in the binary | M1, #1, #4, and #5 | [canonical-content.md](canonical-content.md) |
| Harness definitions | TOML + Markdown | Each harness's names, capabilities, denylist, and overrides of the canonical content | Read by the build | M1, #1; M2, #58; M3, #59; M4, #142 | [harness-definitions.md](harness-definitions.md) |
| Build | Rust, `xtask` crate | Applies each harness's overrides, resolves tokens, checks references, neutrality, and identity, packs the contract, compiles the binary, and renders each harness's plugin and installers | Reads the content and the definitions; writes `dist/` | M1, #1, #4, and #5; M2, #58; M3, #59; M4, #142 | [build.md](build.md) |
| Claude Code plugin | Generated directory | The plugin Claude Code loads, and its catalog: manifest, catalog, skills, subagent, `bin/`, contract and memory hooks | Loaded by Claude Code; its hooks run at session start | M1, #1 to #5 | [claude-code-plugin.md](claude-code-plugin.md) |
| Cursor plugin | Generated directory | The plugin Cursor loads in the editor and `agent` CLI: manifest, skills, commands, subagent, `bin/`, hooks, and `options.json` support | Loaded by Cursor; its hooks run at `sessionStart`, `beforeSubmitPrompt`, and `preCompact` | M2, #58 | [cursor-plugin.md](cursor-plugin.md) |
| Antigravity CLI plugin | Generated directory | The plugin Antigravity CLI (`agy`) loads: `plugin.json`, `hooks.json`, skills, commands as skills, `contract` skill, subagent, and `bin/` | Loaded by Antigravity CLI; its hooks run at `SessionStart` | M3, #59 | [antigravity-cli-plugin.md](antigravity-cli-plugin.md) |
| Codex plugin | Generated directory | The plugin Codex loads from its local marketplace: `.codex-plugin/plugin.json`, skills and commands as `$tightship:<name>`, `verifier.toml`, `terminal-displays.toml`, and `bin/` | Loaded by Codex; user-level session start and end hooks run `tightship` | M4, #142 | [codex-plugin.md](codex-plugin.md) |
| `tightship` binary | Rust | Hooks, memory, status line, options, self-update, local install/uninstall, docs drift check, and sandboxed verifier on the adopter's machine | Run by each harness's hooks and by the agent through `bin/tightship`; reads and writes the vault (files, git) | M1, #5; M2, #58; M3, #59; M4, #142 and #160 | [tightship-binary.md](tightship-binary.md) |
| Gate pipeline | GitHub Actions | Runs every gate on macOS, Linux, and Windows at each pull request | Runs the build, the scan, the docs check, and the tests | M1, #8; M4, #160 | [gate-pipeline.md](gate-pipeline.md) |
| Release pipeline | GitHub Actions | At each push to `main`, builds every target and publishes the latest release with each harness's archive, catalogs, `latest.json`, and installers | Packs the generated plugins with the binaries | M1, #8; M2, #58; M3, #59; M4, #142 | [release-pipeline.md](release-pipeline.md) |
