# Migrations & operations

- **Expand → migrate → contract.** Add the new, backfill it, switch reads and then writes, and only then
  remove the old — never a destructive change in one irreversible step against live data.
- **Schema and code deploy separately, so version N of the schema must serve version N−1 of the code.**
  Every migration is written to be compatible with the application currently running against it. This is
  what makes a rename impossible in one step: add the new column, write both, migrate readers, drop later.
- **Backfills are batched and interruptible** on large tables, with a way to resume and a way to tell how
  far they got.
- **Know what each step locks and for how long.** An operation that is instant on a small table can hold
  a write lock for minutes on a large one — check before running it against real volume.
- **Every migration has a rollback plan**, even when the rollback is "restore and replay". State it before
  running, not after something fails.
- **An untested backup is not a backup.** A restore is rehearsed before any destructive step ships, and
  the recovery point and recovery time are known numbers, not assumptions.
- **Seeds are per environment and idempotent** — the minimum reference data the system needs to boot,
  never a snapshot of someone's local state.
