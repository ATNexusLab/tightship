+++
name = "requirements-engineering"
description = "Use for the method of requirements work: the SRS layout, requirement IDs, permissions, the quality checklist, versioning, and change control."
+++

# Requirements Engineering

Requirements are not static. They are elicited, analysed, specified, validated, and then **managed**:
every change is proposed, analysed for impact, approved, and versioned. A sprint plans against a known
version of them.

## The process

| Phase | What happens | Output |
| --- | --- | --- |
| **Elicitation** | Interview the stakeholders; read the repo, the ADRs, the existing product. Ask only what cannot be inferred. | Raw needs, each with its source |
| **Analysis** | Classify each need (functional, non-functional, business rule, constraint), find conflicts, duplicates, and dependencies, check feasibility, prioritise with MoSCoW. | Needs settled with the stakeholder |
| **Specification** | Write each need as a requirement with its ID, acceptance criteria, and attributes, plus `permissions.md`, into the SRS. | `docs/product/requirements/` |
| **Validation** | Run the quality checklist on every requirement touched and on the whole set. A stakeholder confirms it. | Status `approved` |
| **Management** | Change control, versioning, and trace to epics. | Version history, baselines |

## The SRS — `docs/product/requirements/`

A folder, not one file: people read one area at a time. Folder and file names follow the language of the
docs, as `{{skill:project-docs}}` sets in `folder-names.md`, leaving `README.md` and `CHANGELOG.md`
untranslated. Requirement IDs keep their `FR`/`NFR`/`BR` form, and their anchors stay lowercase ASCII
(`#fr-<area>-01`).

```text
docs/product/requirements/
  README.md                  the SRS front page and the index of every requirement
  overview.md                stakeholders, operating environment, constraints, assumptions and dependencies
  glossary.md                every domain term the requirements use, one line each
  permissions.md             role × action table; omitted with one line in README.md when there is one role
  functional/<area>.md       FR-<AREA>-* of one area
  non-functional/<char>.md   NFR-<CHAR>-* of one ISO/IEC 25010 characteristic
  business-rules.md          BR-*: policies that hold regardless of feature
  open-questions.md          undecided items; each is deleted once settled
  CHANGELOG.md               version history
```

`README.md`:

```markdown
# <Product> — Software Requirements Specification

**Version:** <MAJOR.MINOR.PATCH> · **Date:** <YYYY-MM-DD> · [Changelog](CHANGELOG.md)

## Purpose
The problem the product solves and why it exists.

## Scope
In scope. Out of scope, each with its reason.

## Contents
[Overview](overview.md) · [Glossary](glossary.md) · [Permissions](permissions.md) ·
[Business rules](business-rules.md) · [Open questions](open-questions.md)

## Requirements
| ID | Name | Priority | Status | Milestone |
| --- | --- | --- | --- | --- |
| [FR-<AREA>-01](functional/<area>.md#fr-<area>-01) | <short name> | Must | approved | M1 |
```

The index table is how the whole set is read at a glance; every row links to the requirement.

Each area file (`functional/<area>.md`) opens with its uppercase code (`<AREA>`) and a plain-language
summary: what the system does in that area, for whom, and what it does not do.

### A requirement

One text serves both the team and the developer. Every requirement reads in this order: name, story, what
the system does, acceptance criteria, attributes.

```markdown
<a id="fr-<area>-nn"></a>

## FR-<AREA>-NN — <short name>

> As a <role>, I want <capability>, so that <benefit>.

The system shall <one capability, stated so it can be tested>.

**Acceptance criteria**

- **FR-<AREA>-NN.1** — Given <state>, when <action>, then <observable result>.

| Attribute | Value |
| --- | --- |
| Rationale | <why it exists> |
| Source | <stakeholder, process, ADR, or regulation> |
| Priority | Must / Should / Could / Won't (this release) |
| Status | proposed / approved / retired |
| Milestone | M<N> |
| Since | v<version that introduced it> |
```

- **Functional:** `FR-<AREA>-NN`, with the user story. **Non-functional:** `NFR-<CHARACTERISTIC>-NN`,
  without a story, with a measurable criterion (a number and its unit). **Business rule:** `BR-NN` in
  `business-rules.md`. When a rule depends on several conditions, express it as a decision table (load
  `{{skill:diagrams}}` with {{capability:skill-tool}}).
- `<AREA>` is a short uppercase code declared at the top of its file (`AGT`, `PRV`, …).
  `<CHARACTERISTIC>` is one of the nine ISO/IEC 25010:2023 characteristics: `FUNC` functional
  suitability · `PERF` performance efficiency · `COMP` compatibility · `INTR` interaction capability ·
  `REL` reliability · `SEC` security · `MNT` maintainability · `FLEX` flexibility · `SAFE` safety.
- Use the words in `glossary.md`. State no field types, error codes, literal messages, input limits, or
  calls between parts of the system; those go to the feature's `{{command:spec}}`, which cites the
  requirement IDs it details. When the product is itself a developer tool, its commands and files are its
  users' vocabulary and stay.
- Rewrite an existing requirement into this order and vocabulary only when it next changes, never in bulk.
- **An ID is never reused or renumbered.** A retired requirement stays in place with Status `retired`,
  the version that retired it, and why.

### Permissions — `permissions.md`

`permissions.md` replaces use case diagrams. It holds one table per area matching `functional/<area>.md`
(or one table when the product has a single area), with one row per action, a linked `Requirement` column,
and one column per role. Write cells in plain words: `Yes`, `—`, or a short condition such as `Own only`
or `With approval`.

```markdown
# Permissions

## <Area>

| Action | Requirement | <Role 1> | <Role 2> |
| --- | --- | --- | --- |
| <plain-language action> | [FR-<AREA>-01](functional/<area>.md#fr-<area>-01) | Yes | Own only |
```

## Quality checklist (ISO/IEC/IEEE 29148)

Each requirement is:

- **Necessary** — removing it leaves a stakeholder need unmet.
- **Appropriate (implementation-free)** — states *what* the system does at product level, not *how* it is
  built.
- **Unambiguous** — one reading only; no vague qualifiers ("fast", "easy", "adequate"), open lists
  ("etc.", "and so on"), or escape hatches ("and/or", "if possible", "as appropriate", "TBD").
- **Complete** — states the conditions and boundaries needed to understand it without hidden assumptions.
- **Singular** — one capability per requirement; two "shall" statements, or "and" joining two independent
  behaviors, split into two requirements.
- **Feasible** — achievable within the stated constraints.
- **Verifiable** — each acceptance criterion has an observable result or a measurable number with its unit.
- **Correct** — states the need its source expressed.
- **Conforming** — follows the template and order above, using `glossary.md` terms.

The set as a whole is **complete** (every stakeholder need and process outcome is covered), **consistent**
(no two requirements or business rules contradict, and terms match `glossary.md`), **feasible**,
**comprehensible** to a non-technical team member, **traceable** to its source (and process page, when
there is one), and **able to be validated** by the stakeholder.

## Versioning

[SemVer 2.0.0](https://semver.org/) on the SRS document, starting at `1.0.0`, bumped in the same commit as
every change. Never skip or reuse a version.

| Bump | When |
| --- | --- |
| MAJOR | Scope changes, a milestone's content moves, a requirement's meaning changes incompatibly, or a requirement is retired |
| MINOR | A requirement, acceptance criterion, business rule, or permission is added compatibly |
| PATCH | Wording, spelling, glossary alignment, or attributes change without changing behavior |

Every version gets one entry in `CHANGELOG.md`, newest first, and the version in `README.md` moves with
it. Follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/): heading
`## [<version>] - <YYYY-MM-DD>`, a short paragraph saying why the version changed, then only the non-empty
sections among `### Added`, `### Changed`, `### Deprecated`, and `### Removed` listing the IDs (a retired
requirement under `Removed`). Keep no `Unreleased` section, since every change bumps the version, and no
version comparison links, since an SRS version is not a git tag.

**Baseline:** `{{command:sprint}} plan` records the version a sprint was planned against. A change during a
sprint bumps the version; it enters the running sprint only by the user's decision.

## Change control

1. **Request** — a host issue labelled `requirement-change`: what should change, and why.
2. **Impact analysis** — the requirements, `permissions.md`, and `docs/product/processes/` pages affected,
   and through `docs/product/roadmap/` the epics, specs, and shipped code that depend on them.
3. **Decision** — the stakeholder approves or rejects it; the decision is written on the issue.
4. **Apply** — the user runs `{{command:requirements}}`, which edits the SRS (plus `permissions.md` and
   affected process pages), bumps the version, writes `CHANGELOG.md`, and updates the roadmap's coverage. The
   PR closes the request issue.

**One exception:** a delivery adds to `glossary.md` a domain term whose name and meaning the user confirmed,
with a PATCH bump and its changelog entry. It changes no requirement, so it needs no request.

Backlog refinement in `{{command:sprint}}` is where pending change requests get decided.
