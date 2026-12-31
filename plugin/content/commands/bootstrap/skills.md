# The skills area

## Diagnose and ask

Compare the skills in {{capability:project-skills-folder}} with the repo's actual commands, config, and
procedures, and check whether root `AGENTS.md` lists each one under **Project skills**. Ask to confirm
discovered gates (and any gate the language lacks, with its reason) and any area or step procedures that
belong in skills: release, running the app, subsystem gotchas, or the design tool and its sources when the
project has an interface.

## Write

Each skill is `<name>/SKILL.md` in {{capability:project-skills-folder}}, with `<name>` in lowercase words
joined by `-`, opening with `name` and `description` front matter stating when to use it:

- **`gates`** (for any repo with something to run) — every gate as its exact invocation from the repo's
  config and task runner, cheapest first, with the files it covers: static analysis, type checking,
  formatting, build, tests with the command that runs only some of them, and how to run the app. Mark any
  gate the language lacks `n/a` with its reason.
- **Procedure skills** — one skill per procedure of an area or step discovered or agreed.
- {{capability:project-skill-pointer}}
- Update root `AGENTS.md` → **Project skills** in the same change list and commit.

## Validate

Run **every** gate in `gates` and report its exit code. A failing gate is removed or kept with its failure
stated in the skill — never left looking green; every `n/a` states why. Check front matter on each skill,
confirm no placeholder or TODO remains, and confirm every skill is listed under **Project skills** in root
`AGENTS.md`.
