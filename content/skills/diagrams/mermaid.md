# Mermaid

A Mermaid diagram is a fenced `mermaid` block in the page that owns it, with no image file. It is used for
sequence, state machine, class, and crow's foot diagrams. The other notations have shapes it cannot draw.

## Rendering

Every block added or changed is rendered and looked at. Copy it to `<topic>.mmd` in the scratchpad:

```sh
npx -y @mermaid-js/mermaid-cli -i <topic>.mmd -o <topic>.png -s 2 -b white
```

It needs a Chrome of its own. When it reports none, pass the installed browser with `-p <file>.json`, whose
content is `{"executablePath": "<path of Chrome, Edge, or Brave>"}`.

## Writing each type

- **Sequence,** `sequenceDiagram`: `->>` is a synchronous call, `-)` an asynchronous message, and `-->>`
  a reply. `alt`, `opt`, `par`, `loop`, `break`, and `critical` open a fragment, with `else` or `and`
  between operands and `end` at the end. A bare `else` shows no guard: write `else else`. `+` and `-`
  after the arrow open and close an execution, `create participant` comes before the creation message, a
  `-->>`, and `destroy` before the last one. `ref` does not exist: a `Note over` names the other
  sequence.
- **State machine,** `stateDiagram-v2`: `[*]` is the initial and the final state, and a transition is
  `Open --> Paid: pay [total > 0] / emit receipt`. `state Paid { }` holds other states, `--` inside it splits
  regions, and `<<choice>>`, `<<fork>>`, and `<<join>>` follow `state <name>`. History and entry and exit
  points do not exist.
- **Class,** `classDiagram`: `Order "1" *-- "1..*" Item : contains`. `*--` is a composition, `o--` an
  aggregation, `--` an association, `-->` one that can be followed to its end, and `Account <|-- Savings` a
  generalization. An operation's return type has no colon, `total() Money`: with one, it shows two. Empty
  compartments disappear with `hideEmptyMembersBox: true` under `config.class` in the block's front matter.
- **Crow's foot,** `erDiagram`: `CUSTOMER ||--o{ ORDER : places`. `||` is exactly one, `|o` zero or one, `o{`
  zero or more, and `|{` one or more. A column is `<type> <column> <key>`, in Mermaid's order, and a nullable
  one has the comment `"?"`.

## Look

Each block opens with this front matter, so that every diagram is monochrome like the ones from draw.io:

```yaml
---
config:
  theme: base
  themeCSS: "& { background-color: #FFFFFF; }"
  themeVariables:
    primaryColor: "#FFFFFF"
    primaryTextColor: "#111827"
    primaryBorderColor: "#111827"
    lineColor: "#111827"
    secondaryColor: "#F3F4F6"
    tertiaryColor: "#FFFFFF"
    noteBkgColor: "#F3F4F6"
    noteBorderColor: "#111827"
    edgeLabelBackground: "#FFFFFF"
    activationBkgColor: "#FFFFFF"
    activationBorderColor: "#111827"
    useGradient: false
    dropShadow: none
---
```

The white background keeps the dark lines visible on a dark page. Where the docs are read, look at the block in
the dark theme too: a renderer that drops `themeCSS` gets Mermaid's own theme instead, with no front matter.
`fontFamily` stays out, because it makes Mermaid measure one font and draw another, which cuts the names.

Mermaid places everything by itself. A crowded diagram is fixed by the order of the participants or states, by
`direction LR` or `direction TB`, by shorter labels with `<br>`, or by splitting it. When none of them solves
it, offer draw.io.

## Where it departs from the standard

Seen in Mermaid 12.4.1, with the look above. Say so when the adopter needs a diagram that follows the
standard to the letter, and offer draw.io for it.

- **Sequence:** the lifeline's rectangle has rounded corners and shows again at the bottom. A fragment's
  border is dotted, not solid. A guard is centered in the fragment, not over the lifeline of its first event.
  The title of a `par` operand shows in square brackets, as if it were a guard.
  A destroyed lifeline ends in its rectangle, with the `X` on the message.
- **State machine, class, and crow's foot:** the symbols follow the standard.
