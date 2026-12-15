+++
name = "architecture-reading"
description = "Use before a non-trivial change in an unfamiliar or large codebase, to find where the change belongs."
+++

# Architecture Reading

## When to use

- Before planning a feature, refactor, or bugfix in code you don't already understand.
- When a change crosses a module, layer, or app boundary.
- When reality is suspected to diverge from the repo's documented architecture.
- When the `arch` axis of `{{command:audit}}` checks a new module or a changed boundary.

## Scope the read to the change

Depth is set by the change, not by the size of the repo. A change confined to one layer reads that layer
deeply and the neighbours only where they touch it; a change that crosses layers reads every pass it
crosses, end to end. Mapping a codebase completely is a documentation project — this is not that.
Skip any pass the repo doesn't have (no database, no frontend) and say you skipped it. Propose no
implementation here: map the ground; planning is a separate step.

## Why this order

Read **ground → data → back → front**, then close the seam.

Each layer is constrained by the one before it. Data outlives the code that reads it: the schema records
what the domain actually is, migrations record how it got there, and both survive every rewrite above.
Backend logic is written against that shape whether or not it admits it. The frontend is written against
what the backend exposes.

Reading in the opposite direction builds a mental model out of screens and component props, then spends
the rest of the session revising it every time a constraint below contradicts it — and the contradictions
surface as bugs, not as corrections. Each pass hands the next a set of facts to verify, never assume.

---

## Pass 0 — Ground (the organizational architecture)

Where the code lives and how it ships, before reading any of it.

1. **Repo shape.** Start from `tightship hook map`: every tracked path, folded into folders with their
   file counts when the list runs long. One app or many? Monorepo (workspaces, package graph, shared
   packages) or a single deployable? Name every app and library and what each is *for* — a name is not a
   purpose.
2. **The decided architecture.** The repo's own `AGENTS.md` Architecture section, ADRs, README, docs.
   Record what it *claims*. This is the reference every later pass is checked against.
3. **How it runs and ships.** Package/task scripts, container and compose files, CI/CD pipelines,
   environments and their config sources. The build graph reveals real dependencies that imports hide.
4. **What the history says.** Recent commits and their scope: which areas change together, which are
   frozen, which conventions are current versus fossilized. A convention alive in the last months
   outranks one written in a doc two years ago.
5. **Ownership and boundaries.** Which parts are third-party, generated, vendored, or legacy — and which
   are off-limits. Code you must not touch is architecture too.

**Hand off:** the claimed architecture, the deployable units, and where the change's blast radius ends.

## Passes 1–3 — Data, backend, frontend

Read each pass's file before running it: `data.md`, `backend.md`, `frontend.md`. Each ends with what it
hands to the next.

## Pass 4 — The seam

The passes are separate readings; the architecture is what happens between them. Take **one real field
or one real rule** and follow it across every pass: column → domain type → contract payload →
component prop → rendered value. Then ask:

- **Where is each rule enforced, and how many times?** A rule implemented once is a design. The same rule
  implemented in the database, the service, and the form is three implementations that will disagree.
- **Where is the trust boundary?** Everything the client sends is input. Any rule enforced only in the
  frontend is not enforced.
- **Does the vocabulary survive the trip?** A concept renamed at each layer means no shared language, and
  every future change pays translation cost.
- **What breaks if this changes?** Trace a schema change forward and a UI requirement backward. The two
  answers bound the real cost of the planned work.
- **Where does reality diverge from Pass 0's claim?** Name each divergence explicitly — it is either a
  finding to fix or a decision to record, never something to quietly work around.

---

## The verdict

Unify the passes into one map. Every claim carries a `path:line`.

1. **The architecture as it actually is** — deployable units, layers, boundary rules, and which are
   enforced versus conventional.
2. **The traced path** — one operation from entry to data and back to screen.
3. **The conventions to conform to**, per layer, with the file that best exemplifies each.
4. **Where the planned change's code and its tests belong** — concrete paths, per layer it touches.
5. **What constrains it** — invariants already enforced below, contracts other consumers depend on,
   migrations required, and the blast radius.
6. **Divergences, risks, and unknowns** — documented-versus-real gaps, duplicated rules, leaky
   boundaries, god-modules, ambiguous ownership. Mark anything the plan must resolve before it starts.

## Evidence rules

- **Cite or don't claim.** Every structural statement points at a file and line.
- **Three occurrences make a convention.** One file is an example; two may be a coincidence. Before
  calling something "the pattern here", find it again elsewhere — and prefer the most recently touched
  instance when two idioms coexist.
- **The code outranks the doc, and the doc still matters.** When they disagree, describe the code as the
  truth and the gap as a finding.
- **Say "unknown" out loud.** An unresolved question named in the map is useful; a confident guess that
  turns out wrong poisons the plan built on it.

## Validation checklist

- [ ] Pass 0's claimed architecture recorded, and every later pass checked against it.
- [ ] One operation traced end to end, with `path:line` at each hop.
- [ ] Layers, responsibilities, and crossing rules explicit — and marked enforced vs conventional.
- [ ] Data invariants listed, and every rule duplicated above them flagged.
- [ ] Frontend state sorted by owner; anything trusting the client identified.
- [ ] The planned change's code and test locations named concretely, per layer.
- [ ] Divergences and unknowns stated, not smoothed over.
