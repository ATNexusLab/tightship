# Database

- **Count queries as a function of rows.** Run the same operation at n = 1, 10, 100 and count. Linear
  growth per row is N+1 — the most common backend killer, and invisible on a seeded dev database.
  Designing the model against it is `{{skill:database-design}}`; catching it at runtime is here.
- **Read the execution plan at production-like volume.** A plan on a near-empty table is fiction: the
  engine picks a scan because the table is small, and the index you added is never used where it counts.
- **The slow query log is the cheapest instrument that exists.** Turn it on before profiling application
  code — the answer is usually already sitting in it.
- **An unused index is pure write cost.** Check usage statistics, not existence. The reverse is a candidate
  finding too: a hot filter with nothing supporting it.
- **Pool exhaustion looks like a slow database.** The request is waiting for a *connection*, not for the
  query. Measure wait-for-connection separately from query time — one is capacity, the other is the
  query, and they have nothing to do with each other.
- **Lock wait is not query time.** A fast query blocked for two seconds reports two seconds. Separate
  them before optimizing a query that was never slow.
- **An index in use and a target still missed** is where [`scaling.md`](scaling.md) starts.
