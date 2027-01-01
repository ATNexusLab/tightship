# Templates of the SRS

## The front page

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

## A requirement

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

## Permissions

```markdown
# Permissions

## <Area>

| Action | Requirement | <Role 1> | <Role 2> |
| --- | --- | --- | --- |
| <plain-language action> | [FR-<AREA>-01](functional/<area>.md#fr-<area>-01) | Yes | Own only |
```
