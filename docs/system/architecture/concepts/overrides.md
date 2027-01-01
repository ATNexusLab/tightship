---
covers:
  - crates/xtask/src/build/check/overrides.rs
  - crates/xtask/src/build/check/headings.rs
---

# Overrides

A harness changes a canonical text by section, or as a whole, from its own folder
([ADR 0009](../../../decisions/0009-a-harness-overrides-the-canonical-content-by-section.md)). The override
sits at the same path as the file it changes:

```text
plugin/content/skills/prose-editing/SKILL.md                     canonical
plugin/harnesses/codex/content/skills/prose-editing/SKILL.md     Codex's override
```

It reaches skills and commands, their supporting Markdown, agents, and `contract.md`.

## The format

The front matter declares each change, and the body holds the new text under the same headings:

```markdown
+++
[description]
text = "Use when editing prose a person will read."
reason = "Why this harness needs it"
reviewed = "5e0a7c14"

[[replace]]
section = ["The tells", "Rhythm by rule"]
reason = "Why this harness needs it"
reviewed = "a1b2c3d4"

[[remove]]
section = ["Left alone"]
reason = "Why this harness needs it"
reviewed = "0f9e8d7c"

[[add]]
section = ["Handoff"]
after = ["The pass"]
reason = "Why this harness needs it"
+++

### Rhythm by rule

The new text.

## Handoff

The new text.
```

- `section` is the path of headings that leads to the section, without the file's `#` title. The section runs
  to the next heading of its own level or above, so its subsections go with it.
- `after` names the section the new one follows. Both have the same parent.
- `reason` is one line.
- `reviewed` is the fingerprint of the canonical text the override was written against: the first 8 hexadecimal
  digits of its SHA-256. Leave it out on the first build and the error prints the value.
- To replace the whole text, `[whole]` takes a `reason` and a `reviewed`, and the body is the new text. The
  front matter still comes from the canonical file, and `[description]` can go with it.

The build lists what it applied under each harness:

```text
> Rendering codex into dist/codex/
  skills/prose-editing/SKILL.md: replaced "The tells > Rhythm by rule" (Why this harness needs it)
```

## When the canonical text changes

The build fails on each override of that text and prints the new fingerprint. Read what changed with
`git log -p` on the canonical file, carry into the override what the harness also needs, and set `reviewed` to
the new value. A change elsewhere in the file asks for nothing.

## What the build rejects

| Case | Message, after the override's path |
| --- | --- |
| No canonical file at that path | `overrides <path>, which does not exist` |
| A file that is not instruction text | `an override reaches only the Markdown of a skill, a command, an agent, or the contract` |
| No front matter, or no change in it | `front matter: no +++ block`, `front matter: declares no change` |
| A section that is not there, or that repeats | `the section "<path>" does not exist in <file>`, `… appears more than once in <file>` |
| An added section that is there | `the section "<path>" already exists in <file>; use [[replace]]` |
| An added section away from its neighbor | `the section "<path>" and the one it goes after, "<path>", must be in the same section` |
| No reason | `the section "<path>" needs a reason, in one line` |
| A missing or old fingerprint | `the section "<path>" of <file> is not the one this override was reviewed against; read it, adjust the override, and set reviewed = "<value>"` |
| Two changes over the same text | `"<path>" and "<path>" change the same text` |
| `[whole]` next to a section change, or with no body | `[whole] replaces the entire text, so no section change goes with it`, `[whole] needs the new text in the body` |
| A declared section with no text | `the body has no heading "<heading>"` |
| A heading or text nobody declared | `the heading "<heading>" is under no [[replace]] or [[add]]`, `the body holds text before the first declared section` |
| A heading found twice in the body | `the heading "<heading>" appears more than once in the body; replace the sections that hold it` |
| A heading of the wrong level | `the heading of "<path>" must open with <marks>` |
| A description out of its limits, or in a file that has none | `[description] text must be 1 to 1024 characters in one line`, `[description] works only in a skill, a command, or an agent` |
| A gated contract section removed | `the section "<heading>" is gated by "<option>", so an override may replace it and not remove it` |
| Another harness's name, path, or tool | `"<term>" belongs to <harness>; an override names only its own harness` |

A term two harnesses share, such as a tool both have, is accepted in the overrides of either one. The
[token](tokens.md) rules and the contract's character limit apply to each harness's text after its overrides.
