+++
name = "docs"
description = "Write or realign a group of docs that describe what exists (system, presentation, design, or guides), when the user asks or a closeout finds one outdated. Not for a one-line doc fix"
argument-hint = "[system|presentation|design|guides | optional notes]"
+++

Write or realign the docs that describe what the project is and how it is built, for: {{capability:arguments}}

Before anything else, check that `docs/README.md` exists (`{{command:bootstrap}} site` creates it) and, for
`presentation`, the SRS (`{{command:requirements}}`). When something is missing, say what it is
and the command that creates it, and ask whether to go on before writing anything.

The report ends with one line, `Next: <command or skill> — <why, in one clause>`: with no
`product/roadmap/` or no sprint running, `{{command:sprint}} plan`; otherwise the work in progress. The
next step is named, never started: no command runs the next one by itself. Run by
`{{command:closeout}}`, this command is not a next step: it is part of the delivery being closed.

This command manages four groups of `docs/`, each written on first run and realigned alone on later runs:

1. **`system`** — `system/architecture/` and `system/data-model/`, with their diagrams.
2. **`presentation`** — `presentation/` and its client site, for whoever is outside the project.
3. **`design`** — `product/design/`: the brand, the tokens, and the screens, when the project has an interface.
4. **`guides`** — `guides/`: what a user follows to install, use, operate, or release the product.

If {{capability:arguments}} is one of those four names, target only that group; any other text is a note
about the project.

**This command describes; it never decides.** Its facts come from the code, the ADRs, the SRS, and the
design tool. It asks the adopter nothing about what the product must do and writes nothing in
`product/requirements/`, `product/processes/`, `product/roadmap/`, `specs/`, or `decisions/`. A gap found
there — a behavior with no requirement, a choice with no ADR — is reported with the command that owns it:
`{{command:requirements}}` decides, `{{command:sprint}}` plans, and `{{command:spec}}` specifies.

Load `{{skill:project-docs}}` and `{{skill:diagrams}}` with {{capability:skill-tool}} before diagnosing or
writing. Read `folders` in `docs/README.md` first: the paths below are the English names, and the
repository's own names come from that map (`folder-names.md` in `{{skill:project-docs}}`).

## 1. Diagnosis

Compare each group with what it describes before changing any file:

- **Readers and documents:** which readers `docs/README.md` confirms, and whether their documents from
  `{{skill:project-docs}}`'s **Documents per reader** table exist.
- **Drift:** run `tightship docs check`, and read each doc against the code its `covers` lists, the ADRs,
  and the SRS: does it still hold?
- **Diagrams:** whether each diagram matches the code and is drawn with the tool root `AGENTS.md` records
  under **Conventions**.

- **No group argument:** show the table below with state `up to date`, `outdated`, or `missing`, and ask
  which groups to write. Write nothing before the answer.

```text
| Group | State | What changes |
| --- | --- | --- |
| system | outdated | building-blocks/hook.md misses the update check; containers diagram lacks the vault |
| presentation | missing | overview, scope, features, how it works, technical sheet |
```

- **Group argument given:** compare only that group, show its state and what changes, and ask nothing that
  belongs to another group.

Run the selected groups in order — `system` → `design` → `presentation` → `guides`, since presentation reads
the other two — and complete each through all five steps before the next:

1. **Ask** — load `{{skill:grilling}}` with {{capability:skill-tool}} and ask this group's
   decisions (section 2), one at a time. It says which facts of the repository to confirm. Any decision the
   adopter leaves open is named in the output and never filled in.
2. **Approve** — show the group's change list before writing: every path created, rewritten, or deleted,
   deletions listed apart. Wait for approval.
3. **Apply** — write the group by section 3, and add its folders to the index of `docs/README.md`.
4. **Validate** — run section 4's checks. Fix every failure before committing; never commit red.
5. **Commit, or leave it in the diff** — by who started the command:
   - **The user ran it:** commit that group alone in one Conventional Commit in the repository's commit
     language (pass the message through `{{skill:prose-editing}}`, loaded with {{capability:skill-tool}}).
   - **A delivery ran it**, through `{{command:closeout}}`: commit nothing. The group stays in the delivery's
     diff, next to the code it describes, and the work goes back to the closeout.

## 2. Ask

1. **Documents per reader** (first run, or a reader added or removed): propose the documents of
   `{{skill:project-docs}}`'s **Documents per reader** table for the four readers. Include the "Always"
   column whole, and an optional document only when its case exists in this project, with its reason next to
   it (for example, omit component, class, state, Chen, and crow's foot diagrams on a single-block project with
   no database). Ask word for word: "Docs for: \<readers\> — writes \<documents\>. Confirm, or say what
   changes." Record the confirmed readers in `docs/README.md`, and why any reader is left out.
2. **Presentation language** (`presentation`, when no presentation docs exist or `{{skill:grilling}}` calls
   for it): ask word for word: "Presentation docs in \<language\>. Confirm, or say what changes.", starting
   from the repository's docs language.
3. **Design tool** (`design`, when the project has an interface and root `AGENTS.md` records none): ask which
   tool the team uses to document screens, and record it under **Conventions**.

## 3. Write

- **`system`** — `system/architecture/` by arc42 and C4 and `system/data-model/` by `system.md` in `{{skill:project-docs}}`,
  inferred from the architecture `AGENTS.md`, the ADRs, and the code record, never prescribed. Load
  `{{skill:database-design}}` with {{capability:skill-tool}} for `system/data-model/`. Split any single-file
  doc (`docs/architecture.md`, …) into its folder, keeping its content and updating links.
- **`design`** — `product/design/` by `design.md` in `{{skill:project-docs}}`, from the design tool's exports;
  when a token changes, `docs/assets/stylesheets/docs-theme.css` changes with it.
- **`presentation`** — `presentation/` and `zensical.client.toml` by `presentation.md`, in the confirmed
  presentation language, with `client-site/` in `.gitignore`.
- **`guides`** — one folder per subject, each page one Diátaxis type, by `{{skill:technical-writing}}`.
- Draw every diagram with `{{skill:diagrams}}`, using each type's recorded tool.
- **Realigning** rewrites only what no longer holds, and fixes any doc that contradicts the code or an ADR.

## 4. Validate

- `tightship docs check` exits 0.
- Every `.drawio.svg` carries its diagram (`grep -c mxfile <file>` is not 0).
- `zensical build` exits 0, and the served site passes the crawl and both-themes checks in
  `site.md` of `{{skill:project-docs}}`.
- With presentation docs, `zensical build -f zensical.client.toml` exits 0 and passes the checks in
  `presentation.md`. A client site written for the first time needs its editor task:
  name `{{command:bootstrap}} editor`, which adds it, for the user to run.

## Output

```text
Docs:
- Groups:   [each group run · commit hash, or left in the delivery's diff · validation ok]
- Readers:  [confirmed readers · presentation language]
- Realigned: [docs rewritten and why / none]
- Elsewhere: [gaps for requirements, sprint, or spec / none]
- Open:     [what is declared pending / none]
- Next:     [<command or skill> — why]
```
