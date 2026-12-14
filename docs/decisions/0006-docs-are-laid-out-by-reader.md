# 0006. Docs are laid out by reader, in the repository's language

- Status: accepted
- Date: 2026-12-14

## Context

[ADR 0005](0005-docs-are-laid-out-by-audience-and-lifecycle.md) set out to group the docs by audience, and in
practice grouped them by type. The roadmap, which the whole team follows, shares `docs/work/` with the specs,
which only a developer reads. The requirements open with codes and file paths, so the process team that has
to approve them cannot. `client-docs/` holds a user manual, and nothing presents the scope or the
architecture to someone outside.

Whenever a client, a government secretary, another agency, or an outside tech lead asked about a project, the
document was written from nothing and adjusted several times.

The folder names are English in every repository, even one whose docs are in another language.

## Decision

**Each folder of `docs/` answers to one reader, and what can leave the project sits in one of them:**

```text
docs/
  README.md
  presentation/  whoever is outside the project: what can be sent as it is
  product/       the team: processes/, requirements/, design/, roadmap/
  system/        the developer: architecture/, data-model/
  specs/         the developer: one folder per epic, history
  decisions/     the developer: why, never edited once accepted
  guides/        whoever installs, operates, or releases
  assets/        the local site's files, and the templates of the files to send
```

- Everything is under `docs/`. `presentation/` links nothing outside itself, and `tightship docs check`
  enforces it: being in that folder is what makes a page safe to send.
- It has a page per subject for the lay reader, one technical sheet for the outside engineer, and the user
  manual that was `client-docs/`.
- Names follow the language of the docs, and the terms the market uses in English stay in English. The docs
  skill carries the Portuguese names. `docs/README.md` maps each path to the repository's name for it, which
  is how the commands and `tightship docs check` find the folders.
- Every doc changes in the pull request that changes what it describes, the presentation docs included.

## Consequences

- A document for someone outside exists before they ask for it.
- The same fact is written for the developer and, in short, for whoever is outside. `covers` names the second
  when the first changes.
- The internal site also shows the presentation docs, which ADR 0005 avoided. The team sees what the client
  receives.
- Text for a lay reader may describe what is merged and not yet released, so a page states the phase of what
  is not delivered.
- Every repository on the workflow moves its docs once more, through the bootstrap. The plugin's major
  version changes, since the previous folders are no longer recognized.
- "Wrong when it disagrees with the code" now covers `presentation/`, `product/`, and `system/`. `specs/`,
  `decisions/`, and the sprints stay records of their date.

## Alternatives considered

- **Three roots, one per reader, each with its site.** Rejected: the docs stop being one folder to open, and
  the links between a requirement and the architecture that meets it break.
- **One folder per subject, from the plain page to the technical one.** Rejected: sending the plain version
  means collecting one page from each folder.
- **Marking the pages of `system/` that may be sent.** Rejected: those pages are written for the developer,
  and a sentence about a risk in a marked page would leave with it unnoticed.
- **Generating the outside documents on demand, with none kept.** Rejected: each would come out different and
  need a full review, which is the problem being solved.
