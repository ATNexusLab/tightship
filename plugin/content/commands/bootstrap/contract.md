# The contract area

## Diagnose and detect

Find every `AGENTS.md` and {{capability:harness-instructions-file}} ({{capability:instruction-files-search}},
outside dependency folders) and check for other tools' instruction files (`.github/copilot-instructions.md`
and mirrors).

- **Evolution:** compare each file with the sections, 4,000-character limit, and exclusions below. In the
  change list, mark each existing block as kept, moved to a project skill by name, or cut because the
  repository shows it.
- **Detection:** inspect dependency manifests and lockfiles, toolchain, formatter, and type-checker config,
  container and orchestration files, CI workflows, migrations, and top-level source layout without assuming
  ecosystem names. Read any existing `AGENTS.md` or {{capability:harness-instructions-file}} as a source.
  Check branches (`git branch -r`, protection via `{{skill:project-host}}`) and languages (README, code,
  commit subjects).
  Read the architecture with `{{skill:architecture-reading}}` (loaded with {{capability:skill-tool}}) in its
  pass order; on a codebase large enough that parallel reading repays its cost, propose
  {{capability:explore-agent}} with that lens, its model, effort, and token estimate, and wait for approval.

## Ask

- **Evolution and detection:** the facts of this area are the stack, the architecture as the code shows it
  (and the intended one when the code does not reveal it), the branches (including convention-only
  protection), and the languages. `{{skill:grilling}}` says which to confirm.
- **The pattern new code follows:** when the code holds two, or none that meets the contract's "Where code
  goes", ask which one counts, and recommend the one of the language or the framework.
- **The backend's default architecture:** when the project has a backend and no record of its default, load
  `{{skill:backend-architecture}}` with {{capability:skill-tool}} and ask for it, with the recommendation and
  the signs behind it. Code that already follows one is recorded as it is.
- **Decision:** settle stack, programming languages and scripts, repo shape, architecture, branches, and
  languages one at a time.

## Write

Additive to the global contract — never repeat it. Each `AGENTS.md` is at most 4,000 characters, with these
sections in order:

- **Stack** — languages, frameworks, package manager, as confirmed; never versions the manifest states.
- **Programming languages & scripts** — required, never inferred from another repo: the language for
  application code and the language for new scripts.
- **Architecture** — modules, the backend's default architecture, the pattern new code follows, what departs
  from either, data flow, and ADRs behind it. Records reality or the adopter's choice, never a pattern imposed,
  and it describes rather than commands. The pattern takes a few lines and never the whole tree: "Each module
  in `src/modules/<module>/` has `router.py`, `service.py`, and `repository.py`. `src/legacy/` predates this
  and is not a reference for new code."
- **Conventions** — repo-wide practices not shown by config (entry-point wiring, dev stack composition);
  never carried over from another project, never a lint rule, and never a single-area procedure.
- **Branches** — the integration branch every PR targets, and what reaches `main`.
- **Language** — the repo's language and every part that differs (code and file names, comments, docs,
  commits, branches, UI copy); the chat follows the harness setting.
- **Gotchas** — only traps observed in this repo that hold in every task; a single-area trap goes to its
  project skill.
- **Project skills** — one line per project skill: name and when it applies, never its text.

{{capability:instruction-files-migration}}

**Never put in `AGENTS.md`:**

- An aspirational rule (record reality; put intent in requirements or an ADR).
- Anything already in the global contract or a skill (reference it instead).
- A gate command, a single-area procedure, or an unrun command.
- A catalogue of rejected libraries (those belong in an ADR's `Alternatives considered`).
- Another tool's instruction file: never write `.github/copilot-instructions.md` or its mirrors, remove them
  in evolution, and disable framework auto-blocks in config.

## Validate

Confirm every `AGENTS.md` is 4,000 characters or fewer, names no gate command, repeats nothing from the
global contract, has clean structure, and holds no placeholder or TODO, and that no other tool's instruction
file remains.
