# 0009. A harness overrides the canonical content by section or by whole piece

- Status: accepted
- Date: 2026-12-23

## Context

[ADR 0001](0001-rust-build-and-tokenized-canonical-content.md) gives every piece one authored copy and lets a
harness change only words and short phrases of it, through the tokens its `harness.toml` fills in. The harnesses
and the models they run now differ in more than a phrase: a rule one of them needs can hold another back.
Issue [#222](https://github.com/ATNexusLab/tightship/issues/222) asks for a place where a harness adjusts a
rule without copying the piece that holds it.

The forces:

- An improvement to the canonical text has to keep reaching every harness that did not change that text.
- An override hides the text it replaces. When the canonical text improves later, nothing shows that one
  harness was left behind.
- 34 of the 35 skills, commands, and agents are named by another piece, so a harness that dropped one would
  ship references to nothing ([FR-SKL-03](../product/requirements/functional/skills.md#fr-skl-03)).
- The contract renders to at most 8,000 characters, and each harness is already within 200 of that
  ([NFR-PERF-03](../product/requirements/non-functional/performance.md#nfr-perf-03)).

## Decision

**`plugin/content/` stays the canonical source, and a harness keeps only its differences.** An override lives
in `plugin/harnesses/<harness>/content/`, at the same path as the file it changes. The build applies it before
it resolves tokens, and whatever the override does not mention comes from the canonical file.

- **Reach.** The Markdown a harness loads: skills, their supporting files, commands, agents, and the contract.
  `options.toml`, the vault template, and the files copied as they are stay the same everywhere.
- **Same pieces everywhere.** An override neither drops nor adds a piece or a file. A harness that has a native
  feature points the piece at it. How a harness ships a command, as a command or as a skill, is still its
  renderer's choice.
- **Sections.** An override replaces, removes, or adds sections, each found by the path of headings that leads
  to it, or replaces the whole text. A section takes its subsections with it.
- **Front matter.** Only `description` can change, because the agent reads it to decide when to load a piece.
  `name`, `argument-hint`, `invocation`, `access`, and the contract's gates are the canonical file's.
- **Reasons.** Every change states why the harness needs it.
- **Reviews.** Whatever an override replaces or removes carries a fingerprint of the canonical text it was
  written against. The build fails when that text changes, until someone reviews the override.
- **Names.** An override may name its own harness, with its paths and tools, and no other. It refers to other
  pieces through tokens, as the canonical content does.

The format, and each case the build rejects: [overrides](../system/architecture/concepts/overrides.md).

## Consequences

- A change to a section no override touches still means editing one file.
- A typo fixed inside an overridden section asks for a review, even when the override needs no change.
- The build prints every override it applied with its reason. The list also stands in the repository, in each
  harness's `content/` folder.
- A piece that repeats a heading under different parents, as `bootstrap` does with `Ask` and `Write`, cannot
  have two of them replaced in one override. The sections that hold them are replaced instead.
- 15 canonical files have no section, so an override replaces their whole text or, in a command, the
  description.

## Alternatives considered

- **Whole files only.** Rejected: every canonical improvement would be copied by hand into each override.
- **Text appended at the end.** Rejected: it cannot remove a rule that holds a harness back.
- **More tokens.** Rejected: a token needs a value in every harness, and a rule that differs is longer than a
  phrase.
- **Headings that group the changes**, as [OpenSpec](https://github.com/Fission-AI/OpenSpec/blob/main/docs/concepts.md)
  does with `ADDED` and `REMOVED`. Rejected: with a subsection under its parent's heading, nothing says whether
  the parent is replaced too. The format chosen names an operation and a path, as
  [JSON Patch](https://www.rfc-editor.org/rfc/rfc6902) does.
- **The new text inside the TOML.** Rejected: markdownlint would not read it.
- **A fingerprint for whole pieces only.** Rejected: a replaced section goes stale in the same way.
- **Marks in the built text** that show where an override begins. Rejected: they would ship to adopters and
  spend the agent's context.
