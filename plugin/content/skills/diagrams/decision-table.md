# Decision table

**Source:** [DMN](https://www.omg.org/spec/DMN/), OMG. The specification itself was not read: the rules below
come from [Semantics and Analysis of DMN Decision Tables](https://arxiv.org/pdf/1603.07466) (Calvanese et al.,
2016) and the [hit policies](https://sparxsystems.com/enterprise_architect_user_guide/15.2/model_domains/dmn_decisiontable_hitpolicy.html)
of Enterprise Architect's guide. For anything else, open the specification.

## Standard

- A table has a name, input columns, output columns, and one rule per row.
- A rule matches when every one of its input entries holds. Its output entries are then the result.
- `-` in an input entry accepts any value.
- An input entry is a value, a list (`gold, silver`), a comparison (`>= 18`), or an interval (`[0..18)`,
  where a bracket includes the limit and a parenthesis leaves it out).
- The hit policy says what happens when more than one rule matches:

  | Letter | Policy | Result |
  | --- | --- | --- |
  | `U` | Unique, the default | Only one rule can match. |
  | `A` | Any | Several may match, all with the same output. |
  | `P` | Priority | The match whose output has the highest priority. |
  | `F` | First | The first match, in row order. |
  | `C` | Collect | Every match, or their sum, minimum, maximum, or count. |
  | `R` | Rule order | Every match, in row order. |
  | `O` | Output order | Every match, by output priority. |

## Convention

- It is a Markdown table under the rule it details, with the rule's ID as its name and the hit policy on the
  line above.
- The first column numbers the rules, and the output columns come last, in bold.
- `U` is used unless the rule needs another policy.
- The conditions are in the glossary's words, never a field's or a variable's name.
- Two checks come before it is handed over: no case is missing, and under `U` no case matches two rules.

```markdown
**Hit policy:** U (one rule matches)

| # | Age | Has a guardian's consent | Is a resident | **Enrollment** |
| --- | --- | --- | --- | --- |
| 1 | >= 18 | - | yes | **accepted** |
| 2 | < 18 | yes | yes | **accepted** |
| 3 | < 18 | no | yes | **refused** |
| 4 | - | - | no | **refused** |
```
