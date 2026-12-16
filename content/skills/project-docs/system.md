# The `system/` docs

## `system/architecture/`

**Standard:** the section structure of **arc42**, drawn with the **C4 model**. Both are independent of
any architecture style.

**The content is inferred, never prescribed.** The building blocks, scenarios, and concepts come from the
architecture decided in the repo — its `AGENTS.md` Architecture section, its ADRs, and in detection its
code — and are named with that architecture's own vocabulary. This skill names no style, no layer, and no
kind of component. **Coverage is the whole system,** from infrastructure to interface: every part the
system has is documented somewhere below, and a section it lacks is one line in `README.md` saying why.

| arc42 section | Where |
| --- | --- |
| 1. Introduction and goals | `README.md` — the goal in one paragraph; quality goals link to `../../product/requirements/` NFRs |
| 2. Constraints | a link to `../../product/requirements/overview.md` |
| 3. Context and scope | `README.md` — C4 context diagram, and every external actor and system with what flows |
| 4. Solution strategy | `README.md` — the decided style and key technology choices, each linking its ADR |
| 5. Building block view | `building-blocks/` |
| 6. Runtime view | `runtime/` |
| 7. Deployment view | `deployment.md` |
| 8. Crosscutting concepts | `concepts/` |
| 9. Architecture decisions | a link to `../../decisions/` |
| 10. Quality requirements | a link to `../../product/requirements/` NFRs |
| 11. Risks and technical debt | `risks.md` |
| 12. Glossary | a link to `../../product/requirements/glossary.md` |

- **`building-blocks/`** — `README.md` holds the C4 container diagram and a table: block · technology ·
  responsibility · talks to (protocol) · milestone · link. One file per block: its job, what it never
  does, its inner blocks (C4 component diagram and table), and what someone needs to change it safely.
  The sections of a block's file come from what that block is.
- **`runtime/<scenario>.md`** — one scenario the architecture must get right, end to end across every
  block it crosses: numbered steps, each naming the block that acts and whom it talks to.
- **`deployment.md`** — every environment and where each block runs in it, with the C4 deployment
  diagram; for software installed on the user's machine, how it is packaged and installed. Delivery —
  CI/CD, gates, release — lives here too, since it is how blocks reach their environments.
- **`concepts/<concept>.md`** — one per concept that cuts across blocks, named by the architecture.
  Security is always one of them.
- **`risks.md`** — each known risk or piece of debt: what it is, its consequence, and the issue that
  tracks it.

Everything not built yet is still drawn, marked with its milestone and dashed, so the map shows the whole
system from day one. A section that only describes something another doc owns is a link, never a copy.

## `system/data-model/`

The method — access patterns first, identity, invariants — is `{{skill:database-design}}`. This folder is its
record.

- `README.md` — the physical model diagram, the invariants, and a table: entity · one-line meaning ·
  milestone. The conceptual model, a Chen diagram, is added when the entities are discussed before the tables
  or the data is not in a database.
- **The physical model is always documented, as a diagram, never text.** It exists in every project with a
  database, however wide it gets, and no per-entity file or attribute table in Markdown restates it.
  `diagrams/physical.drawio.svg` is the model as the engine holds it: every table with its columns, types,
  nullability, primary key, foreign keys and unique constraints, and the cardinality of every relation.
- **It is drawn whole and per module.** `physical-<module>.drawio.svg` sits next to the complete diagram,
  never instead of it. A table another module owns appears there as a header-only box. Whoever changes a
  table changes the complete diagram and its module's.
- **The physical diagram is read from the database, never from the docs or from memory.** Apply the
  migrations to a throwaway database, query its catalog for columns, types, nullability and constraints,
  and generate the draw.io XML from that. `README.md` states how many migrations were read and when.
- What a diagram cannot show — an invariant, a domain rule, what deleting a parent means — is one line
  under `Invariants` in `README.md`.
- `access-patterns.md` — operation · reads/writes · filter and order · expected volume.
- `storage.md` — a database: engine, indexes, row-level policies, migration path; the tables and keys
  are the physical diagram's. Files: path · format · written by · lifecycle.
