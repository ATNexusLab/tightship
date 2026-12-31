# Pass 2 — Backend

How the domain shape becomes behavior and a contract.

1. **Entrypoints.** Bootstrap file, server start, route or handler registration, background workers,
   scheduled jobs, message consumers. Establish every way work enters the system, not just the HTTP one.
2. **Trace one real operation end to end**, with `path:line` at each hop: entry → validation →
   authorization → application logic → domain rules → data access → response. This reveals the actual
   architecture faster than any folder tree.
3. **Name the layers and the crossing rules.** What may call what, in which direction, and whether the
   rule is *enforced* (types, lint boundaries, module structure) or merely *conventional*. Note where
   dependencies invert and where the boundaries between layers are defined.
4. **Locate the domain rules.** Are they in one layer, or scattered across handlers, services, and the
   database? Every duplicate of a rule is a place it can drift.
5. **Cross-cutting mechanics.** Validation, error handling and mapping, authorization, configuration and
   secrets access, logging and correlation, caching, transactions. Each has exactly one idiom here —
   find it and match it.
6. **The exposed contract.** Endpoints, schemas, events, or IDL — and where its types are defined.
   This is the frontend's entire view of everything above.

**Hand off:** the layer map, the one traced path, the conventions to match, and the contract's surface.
When this pass stops being a reading and becomes a structural decision — where a new module or layer
belongs — follow the repo `AGENTS.md` Architecture section. Where it does not cover the case, load
`{{skill:backend-architecture}}` with {{capability:skill-tool}} and take its recommendation to the user, who
decides.
