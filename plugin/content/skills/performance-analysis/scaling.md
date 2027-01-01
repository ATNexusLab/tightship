# When the index is not enough

Come here when the query asks only for what it needs, the plan at real volume uses the index, and the target
is still missed. Each way out serves one cause, and applied to another it adds cost and changes nothing: a
read replica runs a slow query just as slowly.

## The cause picks the way out

| What was measured | Way out | Costs |
| --- | --- | --- |
| The same heavy calculation runs again and again over data that barely changed | **Precomputed result**: store the answer | The answer may be late |
| Reads take the database server to its limit, and each query is already fast | **Read replica**: a copy of the database that only serves reads | One more server, and a reader may not see what was just written |
| Most of the table is old rows that almost nobody reads | **Archiving**: move them out of the table | The old rows are harder to reach |
| The table is very large, and its queries filter by the same column, such as a date | **Partitioning**: split the table by that column | The table is rebuilt, and a query without that filter reads every part |

**When more than one fits, start with the easiest to undo**: precomputed result, read replica, archiving,
partitioning. The order only breaks a tie; it is not a sequence to go through.

The plan shows the measurement, the cause, and the cost, and the user confirms them before anything is built.

## What each one needs

- **Precomputed result.** It is a copy, and answers the three questions `{{skill:database-design}}` asks of
  one, loaded with {{capability:skill-tool}}. Show the user how old the number is when that can mislead.
- **Read replica.** A read that decides a write goes to the primary, and so does the screen that shows what the
  user just saved. Measure the delay of the replica and alert on it.
- **Archiving.** The user sets the period and says who still needs the old rows. Rows are copied, checked, and
  only then removed, in batches. The erasure of personal data reaches the archive. When nobody needs them and
  no rule keeps them, deleting is cheaper than archiving.
- **Partitioning.** The column comes from the filter most queries already have. Check what the engine asks of
  unique constraints, which often have to include that column. Creating the next parts is automated, and the
  migration follows `{{skill:database-design}}`.

Splitting the data across several databases is a decision about the architecture, and starts with the user.
