# Modeling

Each choice here is weighed case by case. The plan shows the shape recommended, the signs behind it, and what
it costs, and the user confirms it. A project that already models one of these cases its own way keeps it.

## Which module owns a table

Every table has one owner, the module whose rules decide what its rows may hold.

| Another module wants to | Rule |
| --- | --- |
| Write | It calls the owner, always. A write from outside skips the owner's rules, and nothing reports it. |
| Refer to a row | A foreign key to the owner's main table, not to a table that only details it. |
| Delete a row its own rows refer to | It never cascades across modules: the database refuses, and the owner decides. |
| Show, filter, or sort by a value | A join, or a relation of the ORM. |
| Decide a rule ("may this customer buy?") | It asks the owner. A join would copy the rule into the query. |
| Report over several modules | One query with a name, kept in one place, not a join rewritten in each screen. |

- **The cost is in the rename.** Before changing a column, search the whole repository for who reads it.
- **When splitting the modules into services is already decided**, the tables of different modules share no
  foreign key and no join, so that they can move apart. "We may split one day" is not a decision.

## One fact, one place

- **Start normalized, up to the third normal form**: each column depends on the key of its own table and on
  nothing else.
- **A value fixed by an event is not a copy.** The price charged, the address shipped to, and the rate applied
  are facts of that event, stored with it from the start. The current price is another fact.
- **A copy made for speed waits for a measurement.** It comes after the query and the index were improved and
  the read is still slow, as `{{skill:performance-analysis}}` measures it, loaded with
  {{capability:skill-tool}}.
- **Every copy answers three questions in the plan**: what updates it (the engine, or a single code path), how
  late it may be, and how it is rebuilt from the source. Without the three answers, it is not created.

## A hierarchy

Categories inside categories, departments, replies to replies: any tree whose depth varies.

- **Each row refers to its parent**, with a foreign key to the same table. Moving a branch changes one row, and
  a recursive query reads the levels.
- **Refuse a cycle when the parent changes.** A row placed under its own descendant can make the recursive
  query run forever. The check and the write go in one transaction that two simultaneous moves cannot both
  pass.
- **A slow read adds a copy, and the parent stays the truth.** The copy is the full path stored in each row, or
  a table with one row per ancestor and descendant. Both read a branch without recursion and are rewritten when
  it moves.
- **Fixed levels are not a tree.** When each level is a different thing, such as state, city, and district,
  each one is a table.

## History

An update erases the previous value. Ask which question about the past the system has to answer:

| The question | The shape |
| --- | --- |
| None | Only the creation and update instants. No history. |
| What was the value in that event? | The value stored with the event, as above. |
| Who changed it, when, and from what to what? | A change log: a table that only receives rows. |
| Which value was in force on that date? | Versions: one row per value, with the start and the end of its period. |

- **Always ask when the data is money, a permission, or the state of a process.** History nobody asked for
  cannot be recovered later.
- **A change log outlives the row it describes**: no foreign key deletes it. It holds copies of personal data,
  so retention and erasure reach it too.
- **Versions never overlap**, and the database refuses two periods of the same record that do. The end of one
  is the start of the next and belongs only to the next, and the row in force has no end.
- **The value in force is read in one place**, a view or a single query. A read that forgets the period returns
  the same record several times.

## A relation to several kinds of entity

A comment may belong to an order, a customer, or a contract, and a foreign key points to one table. Weigh the
signs together; none decides alone.

| Form | Points to it | Costs |
| --- | --- | --- |
| One column per kind, and a constraint that exactly one is filled | Few kinds that rarely change, with the same data | Each new kind alters the table |
| One table per kind | Each kind has data, rules, or a volume of its own | Listing them together joins the tables with a union |
| A parent table: each entity has a row in it, and the relation points there | Many kinds, or new ones often, and the link cannot be lost | One more row per entity, and one more join |
| A pair of columns, the kind and the identifier | The framework offers it, the kinds change often, and an orphan is tolerable, as in a notification | The database does not check that the target exists |

- **When an orphan causes damage**, as in a payment, a permission, or a document, that weighs heavily against
  the pair.
- **With the pair, the plan says what removes the orphans** when a target is deleted, and indexes the two
  columns together.
