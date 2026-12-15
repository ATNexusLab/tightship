# Pass 1 — Data

The most honest description of the domain, because it is the hardest to change.

1. **The entities and their relations.** Read the schema or migrations, not the model classes. Keys,
   foreign keys with their on-delete behavior, unique constraints, nullability.
2. **The invariants the data enforces itself.** Constraints, checks, defaults, triggers, generated
   columns. Anything guaranteed here does *not* need re-guaranteeing above — and anything guaranteed
   only above is a rule the database will happily let something else violate.
3. **The state machines hiding in enums and status columns.** List the legal values and infer the legal
   transitions. Most domain logic upstream is a partial implementation of these.
4. **The real query patterns.** Indexes are the record of what the application actually asks for.
   An index nobody's query matches, or a hot filter with no index, is a candidate finding.
5. **How code reaches the data.** ORM, query builder, raw statements, stored procedures — and whether
   more than one mechanism coexists. Note transaction boundaries and any row-level access rules.
6. **How the schema changes.** Migration tooling, naming, whether migrations are reversible, whether
   destructive steps are staged. This is the cost of any change you propose here.

**Hand off:** the domain's true shape, the invariants already enforced, and the transition rules.
When this pass stops being a reading and becomes a modeling decision — a new table, an index, a
migration — load `{{skill:database-design}}` with {{capability:skill-tool}} and continue there.
