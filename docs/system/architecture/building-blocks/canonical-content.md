---
covers:
  - plugin/content/**
---

# Canonical content

**Lives in:** `plugin/content/` · **Milestone:** M1, epics #1, #3, #4, #5, and #6

The only authored copy of every workflow piece
([NFR-MNT-01](../../../product/requirements/non-functional/maintainability.md#nfr-mnt-01)):
`skills/<name>/SKILL.md` with its supporting files, `commands/<name>.md` with its own in `commands/<name>/`,
and `agents/<name>.md`. Each piece opens with TOML front matter between `+++` lines. `options.toml` lists
the adopter's [options](../concepts/options.md) (M1, #3), and `contract.md` is the
[contract](../concepts/contract.md), its front matter naming the sections an option turns off (M1, #4).
`vault-template/AGENTS.md` holds the rules a new [vault](../concepts/memory.md) starts with; it holds no
token, because the binary embeds it as written (M1, #5). The command `handoff` is the first piece to read an
option, through `{{option:memory}}`, and the closeout command checks memory again (M1, #6).
Since M3 (#118), `skills/delivery/` carries the rules from an approved plan to its diff, and to the
commit and the pull request when the adopter asks for them (#218). The bootstrap
names the project skills' folder through the capability `project-skills-folder`, since `.agents/` belongs to
one harness's terms, and its pointer comes from the capability `project-skill-pointer` of each harness.
Since #140, `skills/prose-editing/` edits prose written for people, the pass humanizer used to make.
Since #158 (M3), `skills/production-artifact/` keeps every production artifact to what runs in production,
and the bootstrap writes `.zed/` next to `.vscode/` for the editors the adopter confirms.

Since #174 (M5), `skills/diagrams/` picks each notation by the question it answers, with one file per notation
and per drawing tool ([ADR 0007](../../../decisions/0007-a-diagram-is-picked-by-the-question-it-answers.md)).

Since #206 (M5), `commands/share.md` turns the presentation docs into a PDF, Word document, or slides cut for
one recipient through `tightship docs export`.

Since #213, `commands/docs.md` writes and realigns the docs that describe what exists, and the bootstrap's
`site` area keeps only the structure of `docs/` and its local site. `skills/workflow/` holds the sequence of
commands by situation. What a command needs before it starts and the `Next:` line it ends with are in the
command itself since #234, so no run loads that skill for one row.

Since #198, a large skill (`architecture-reading`, `database-design`, `project-docs`) keeps a short
`SKILL.md` and moves what only some tasks need to files it names and reads on demand. Since #234,
`project-host`, `delivery`, `requirements-engineering`, and `performance-analysis` do too. A piece that needs
another tells the agent to load it, and a rule that decides the adopter's project, such as the pagination
style or the rate-limit keys, is asked of the adopter instead. `api-design` keeps only the rules that
change what the agent would write without it, and its description fires when a route changes, not only
when a contract is designed.

The interface skills follow the order of the work: `brand` decides positioning and identity,
`design-system` turns them into tokens and components, `frontend` builds screens from both, and `pwa` adds
installation and offline use. `frontend` keeps the rules every stack shares in its `SKILL.md` and one file
per UI library, framework, and styling layer under `layers/`, read only for the layers the project uses.

Since #236, `backend-architecture` replaces `hexagonal-architecture`. Its `SKILL.md` weighs the layered and the
hexagonal architecture for the project and for each module, and one file per case holds the rules of each one,
messaging, authentication, and observability. The bootstrap, `grilling`, `architecture-reading`, and
`code-audit` load it when the architecture is being decided. Since #237, `ecosystems/` holds the recommended
structure of nine backend ecosystems, one file each, and the agent reads only the project's. Where the official
docs recommend a structure it is theirs; where they leave it open, it is what guides and real projects share,
and the file says so.

Since #239, each framework file under `frontend/layers/` opens with a "Structure" section: a short tree,
the rules it does not show, and the official link. It sits in the file the agent already reads, not in
one of its own. A piece starts beside its route and moves to a folder of its subject when several routes
use it, except where the framework sets another structure. React Router and TanStack Router have files of
their own, so a Next.js project does not load them.

Since #240, the look has a method, split by case. `design-system/new-look.md` finds the base of a look,
its audience first, and plans it, `frontend/new-screen.md` holds the arrangements, the draft the adopter
chooses from, and the critique of a new or redesigned screen, and neither is read for a small change.
`design-system/generic-look.md` holds the only list of generic looks, and `brand` and `frontend` read it
from there.

Since #238, the `SKILL.md` of `api-design` holds the rules every API shares and the signs that point to each
style, and `rest.md`, `soap.md`, `graphql.md`, `rpc.md`, and `events.md` hold the errors, the contract format,
and the limits of one style each. The agent reads only the files of the styles the task touches. `events.md`
covers what a webhook or an event promises its receiver; how it is sent stays in `backend-architecture`.

Since #241, `database-design/modeling.md` holds the rules on which module owns a table, on copies, and on
hierarchies, histories, and relations to several kinds of entity. `backend-architecture` sends the reading of
another module's tables there. `performance-analysis/scaling.md` holds what to do when an index is not enough,
chosen by the measured cause. Neither names a database engine.

Since #242, a command keeps the text of a single case in a supporting file it links, such as
`commands/bootstrap/site.md`, and the agent reads it only in that case. The file opens with a `#` title, always
is Markdown, and never holds `{{capability:arguments}}`, which a harness fills only in the command itself.

A text that has to differ in one harness is changed by that harness's
[override](../concepts/overrides.md), and the canonical file stays as it is for the others (#222).

**It never** names a harness, a harness path, or a harness tool
([NFR-FLEX-06](../../../product/requirements/non-functional/flexibility.md#nfr-flex-06)), and never
writes another piece's name literally. Both go through [tokens](../concepts/tokens.md). The build rejects
a symbolic link in it, so no file from outside the repository ships. `.gitattributes` checks every file
out with LF line endings.

**To change it safely:** edit the one file, run `cargo xtask build`, and read the errors it lists. The
front matter keys and every rule the build enforces are in the [epic #1 spec](../../../specs/canonical-source-and-build/build-the-plugin.md).
When a harness overrides the text you changed, the build asks for a review of that override.
