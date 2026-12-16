# Chen

**Sources:** [The Entity-Relationship Model](https://www.comp.nus.edu.sg/~lingtw/papers/tods76.chen.pdf), Chen,
ACM TODS 1(1), 1976, and the notation textbooks teach from it, as in
[the slides](https://www.cs.purdue.edu/homes/bb/cs448_Fall2017/lpdf/Chapter03.pdf) of Elmasri and Navathe's
*Fundamentals of Database Systems* (Figure 3.14). Neither is a formal standard. Where the two differ, the
textbook notation is followed.

## Standard

| Element | Shape |
| --- | --- |
| Entity | rectangle |
| Weak entity, which has no key of its own | double rectangle |
| Relationship | diamond |
| Identifying relationship, which links a weak entity to its owner | double diamond |
| Attribute | ellipse |
| Key attribute | ellipse, name underlined |
| Multivalued attribute | double ellipse |
| Composite attribute | ellipse linked to the ellipses of its parts |
| Derived attribute | dashed ellipse |
| Total participation: every one of the entity takes part | double line |
| Partial participation: some may not | single line |

- **The cardinality is `1`, `M`, or `N`, next to the entity it counts.** A department has many employees and
  each works in one: `1` goes next to the department and `N` next to the employee.
- **The double line goes on the side of the entity that must take part.** An employee must have a department:
  the line between the employee and the relationship is double.
- A relationship links one, two, or more entities, and two entities may have several.
- An entity linked to itself has the role written on each line: `supervisor`, `subordinate`.
- A relationship may have attributes of its own.

## Convention

- It is drawn when people discuss the concepts before the tables exist, or when the data is not in a
  database. With the tables settled, the crow's foot diagram is enough.
- Entities are singular nouns and relationships are verbs, read from left to right or top to bottom, both in
  the glossary's words.
- The entities and relationships form rows and columns, and each entity's attributes fan out on its free sides,
  evenly spaced, so that no line to an attribute crosses another.
- The attributes shown are the key and those a reader needs to tell the entity apart. Types and foreign keys
  stay out.
- `(min,max)` is not used. The textbook puts each pair on the opposite side from `1` and `N`, which invites
  swapping them, and the double line already says what is required.
