---
covers:
  - plugin/harnesses/*/harness.toml
  - crates/xtask/src/build/harness.rs
  - crates/xtask/src/build/harnesses.rs
---

# Harness definitions

**Lives in:** `plugin/harnesses/<harness>/harness.toml` · **Milestone:** M1, epic #1 (Claude Code); M2, epic #58
(Cursor); M3, epic #59 (Antigravity CLI); M4, epic #142 (Codex)

The per-harness place of
[ADR 0001](../../../decisions/0001-rust-build-and-tokenized-canonical-content.md): the only files that
may name a harness. Each one holds:

- The plugin's manifest values.
- How the harness names each kind of piece, such as `/{plugin}:{name}` for a command in Claude Code,
  `/{name}` in Cursor and Antigravity CLI, and `${plugin}:{name}` in Codex, and how it renders an option
  for a piece, `${user_config.{name}}` in Claude Code (M1, #6) and `{name}` in the other harnesses.
- The text of every capability token.
- The tools a read-only subagent gets (`Read, Grep, Glob, Bash` in Claude Code;
  `view_file, list_dir, find_by_name, grep_search, run_command` in Antigravity CLI, M3, #59).
- `[clean]`: the leftovers of the companion plugins tightship replaced, and of its own older versions, that
  `tightship hook clean` removes: the commands that uninstall a plugin, each run while a path exists, the
  paths, the JSON entries, and the status line text, all under the home folder (#140). The plugin depends on
  no other plugin since #140, which removed `[[companions]]` and `[install.companion-steps]`.
- The denylist the neutrality check applies, across every harness in `plugin/harnesses/`, to the canonical content
  and to the binary's sources in `crates/tightship/src/` (#78).
- `[contract] limit`: the most characters one hook may put in the context (M1, #4).
- `[contract] compaction-notice`, optional: a line the build puts under the title of the contract's first
  part, counted against the limit, for a harness whose hooks do not fire after a compaction (#109).
- `[skills] body-limit`, optional: the most bytes of a skill's body, after its front matter, the harness
  loads. The build fails on a skill whose rendered body passes it; Antigravity CLI loads only the first
  24000 (#162).

Next to it, `content/` holds the harness's [overrides](../concepts/overrides.md) of the canonical content,
each at the path of the file it changes (#222). A harness with nothing to change has no such folder.

**It never** holds a copy of a canonical text. A phrase that varies by harness is a capability in
`harness.toml`, and a rule that varies is an override of its section.

**To change it safely:** a capability added to the content needs an entry in every harness's file, or the
build fails. So does a `[plugin] repository` that differs from another harness's, since the installers take
it from one harness and `package` from each (#111). Adding a harness adds a folder and a renderer, and
leaves `plugin/content/` untouched ([NFR-FLEX-07](../../../product/requirements/non-functional/flexibility.md#nfr-flex-07)).
