# Crow's foot

**Source:** no single standard exists. The variant is Information Engineering, as Terry Halpin describes it in
[Entity Relationship modeling from an ORM perspective: Part 3](https://www.orm.net/pdf/JCM13.pdf), a secondary
source: the originals of Everest, Finkelstein, and Martin were not read.

## Standard

- An entity is a rectangle with its name, and its attributes may sit in a compartment below.
- A relation is a named line between two entities.
- Each end says how many of the entity **on that side** relate to one on the other. The inner symbol is the
  minimum, and the one next to the box is the maximum:

  | End, from the line to the box | Meaning |
  | --- | --- |
  | bar, bar | exactly one |
  | circle, bar | zero or one |
  | circle, crow's foot | zero or more |
  | bar, crow's foot | one or more |

- The Barker and Finkelstein variants give other meanings to some of these symbols and do not mix with it.

## Convention

- One box per table, with the table's name in the header. A many-to-many relation is a table, and each
  foreign key is a line.
- One row per column: `<key> <column> : <type>`, where the key is `PK`, `FK`, `UK`, or blank. A nullable
  column ends in `?`. A composite unique constraint is its own last row.
- At the referenced table, the end is exactly one, or zero or one when the foreign key is nullable.
- At the table with the foreign key, the maximum is one when the key is unique and many otherwise. The
  minimum is zero, unless a documented rule demands one.
- The table the others point to is in the center or at the left, and tables of the same subject sit together.
- The relation's name is a verb, read from left to right or top to bottom.
- A table not built yet is dashed, and the legend says so.
- Servers, replicas, and backups stay out.
