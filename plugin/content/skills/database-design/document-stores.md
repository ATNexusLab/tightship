# Document & key-value stores

The relational sections above still apply to identity, lifecycle, tenancy, and migrations. These are the
differences that bite.

- **Model by access pattern, not by domain shape.** Without joins, the document's structure *is* the query
  plan. Design the reads first and let them dictate the layout.
- **The partition/shard key is effectively permanent** and decides both distribution and which operations
  stay cheap. A key that concentrates traffic on one partition is a rewrite, not a tuning exercise.
- **Denormalization is a copy, and copies drift.** For every duplicated field, name what reconciles it and
  how stale it may be. "It'll be updated together" is not a mechanism.
- **Atomicity usually stops at the document.** An invariant spanning two documents is not guaranteed —
  either it fits in one document, or the model must tolerate it being temporarily false, deliberately.
- **Unbounded growth inside a document is a design error.** Arrays that append forever hit a size limit
  and make every read of that document more expensive. Split before that.
- **Schemaless still has a schema** — it just lives in the code. Version it, validate on write, and state
  how old shapes are read.
