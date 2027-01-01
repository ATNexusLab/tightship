# Without the contract

English · [Português](without-the-contract.pt-BR.md)

With the `contract` option off, the session no longer loads the workflow's rules. Every skill and command
still loads and works. Each one holds the rules of its own step, so it does the same with the contract off.
The session loses the rules every task needs: the hard lines, how a convention yields to your decision, the
rules for code and for done, and the memory rules. The agent then goes by your repository's `AGENTS.md` and
its own judgement.

Eight pieces still point to the contract instead of repeating it:

| Piece | What it refers to | What it does with the contract off |
| --- | --- | --- |
| `bootstrap` | The whole contract: the `AGENTS.md` it writes adds to the contract and never repeats it | Writes the same `AGENTS.md`, which leaves out everything the contract covers. Those rules then exist nowhere unless you add them to the repository |
| `delivery` | What done means, the hard line on Git and host actions, and the rule on where code goes | Runs the same steps and still commits only when you ask. What done means then comes from your repository's gates, and where code goes from its `AGENTS.md` and its framework's practice |
| `grilling`, `closeout` | The rule on where code goes | Still list the files and propose splits, by your repository's `AGENTS.md` and its framework's practice |
| `backend-architecture` | The rule on where code goes | Still chooses the architecture and the modules. Where each file goes then comes from your repository's `AGENTS.md` and its framework's practice |
| `code-audit` | The comment, naming, and organization rules, when your repository has none | Checks names against the five defects it lists, files and folders against the five points it names, and comments only against your repository's rule |
| `sprint`, `epic` | The rule on what a request covers, before a commit | Have no rule of their own on when to commit; your harness's default applies |
