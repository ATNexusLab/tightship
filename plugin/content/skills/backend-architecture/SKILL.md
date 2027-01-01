+++
name = "backend-architecture"
description = "Use when choosing a backend's architecture, adding or restructuring a backend module, or working on queues and scheduled jobs, login and sessions, or logs and traces."
+++

# Backend Architecture

Two architectures serve almost every backend, and one project may use both. This skill says how to choose,
what holds in either, and where background work, login, and observability start. Every choice here is a
starting point to recommend with its reason: the user decides, and a decision recorded in the `AGENTS.md`
replaces it.

**Scope.** The language, the framework, the ORM, and every product are the repository's. This skill names
roles, and the framework names the files.

## Read what the task needs

Planning counts: read the file of the case before the plan that includes it, not only before the code.

| The task | Read |
| --- | --- |
| Plans, writes, or changes a layered module | [`layered.md`](layered.md) |
| Plans, writes, or changes a hexagonal module | [`hexagonal.md`](hexagonal.md) |
| Runs work outside the request: a queue, an event, a scheduled job | [`messaging.md`](messaging.md) |
| Touches login, sessions, tokens, or logout | [`authentication.md`](authentication.md) |
| Decides what the running system records | [`observability.md`](observability.md) |

**The structure of the ecosystem.** Before planning where a module's files go, or writing them, read the one
file of the project's ecosystem. It has the tree of a layered application and of one hexagonal module, the
names, and the sources.

| The backend uses | Read |
| --- | --- |
| NestJS | [`ecosystems/nestjs.md`](ecosystems/nestjs.md) |
| Express, Elysia, Hono, Fastify, or another JavaScript framework with little structure of its own | [`ecosystems/js-microframeworks.md`](ecosystems/js-microframeworks.md) |
| FastAPI | [`ecosystems/fastapi.md`](ecosystems/fastapi.md) |
| Django | [`ecosystems/django.md`](ecosystems/django.md) |
| Laravel | [`ecosystems/laravel.md`](ecosystems/laravel.md) |
| Spring Boot | [`ecosystems/spring-boot.md`](ecosystems/spring-boot.md) |
| ASP.NET Core | [`ecosystems/aspnet-core.md`](ecosystems/aspnet-core.md) |
| Go, with any router | [`ecosystems/go.md`](ecosystems/go.md) |
| Rust, with any framework | [`ecosystems/rust.md`](ecosystems/rust.md) |

- **The tree is where a new project starts**, and where a reorganization starts when the user rejects the
  current structure. A project with a pattern of its own keeps it.
- **A tree is not a list to fill.** A file marked "only when there is one" is created when its role exists.
- **Any other ecosystem** follows the principles of this skill and its official docs on project structure,
  found and read first. The plan names the page used.

## The two architectures

- **Layered:** the entry receives the request, the rule layer decides, and data access reads and writes.
  The rule layer may use the ORM directly, and a layer with nothing to do is left out.
- **Hexagonal:** the rules know no framework, database, or transport. They declare what they need in an
  interface, the port, and an adapter fulfils it with a technology. The cost is each interface and the
  conversion of data on both sides of it.

## Choosing

Weigh the signs together, case by case; none decides alone.

| Points to layered | Points to hexagonal |
| --- | --- |
| Most operations create, read, update, or delete a record | Many rules combine and change often, enough to be worth testing with no database or network |
| Each rule stands on its own and is short | The rules are what the product sells, and outlive the technology around them |
| The framework keeps rules and data in the same model, as an active record does | The framework leaves the rules free of its types |
| One entry, or several that call the same rule layer | Several entries and several outside services meet in the same rules |
| One outside service may change: a single interface for it is enough | Several outside services already have more than one implementation |

- **With no clear sign, recommend layered.** It costs less, and a module can move to hexagonal later.
- **A guess is not a sign**: "the project will grow" or "we may change the database one day" weighs
  nothing.
- **The project's default is what most of the system calls for.** It is a convention: a hexagonal project
  keeps its user records layered, and a layered one may have a hexagonal payroll.

## Confirming and recording

- **The default is asked once**, in the bootstrap or before the first backend work with no record of it,
  with the recommendation and the signs behind it.
- **A module that departs from the default** has the reason in its row of the plan's table, and the ok to
  the plan confirms it.
- **A change inside an existing module follows the architecture it has.** When the module no longer fits
  it, the plan proposes the switch as a stage of its own, before the change. If the user refuses, it stays
  as it is.
- **The root `AGENTS.md` records** the default and each departure in a few lines, in the same diff.

## Modules

- **A module is a feature the user recognizes in the system.** The records of an entity live inside the
  feature that uses them, and never become a module only because the table exists.
- **Files are grouped by feature or by layer, and the user chooses.** By feature, what changes together
  stays together, and the cut is decided early. By layer, a small system needs no cut, and each feature
  spreads as it grows. Recommend by the size and the number of features.
- **The framework's own structure wins** over both, folders and file names included. Follow its official
  docs.
- **A service with one feature has no folder of modules.**
- **A module uses another only through what the other exposes**, by the means the language or the framework
  has: an export list, a visibility keyword, a package boundary. No file is created only for that. The
  internal files of a module are never reached from outside, and its tables are never written from outside.
  What another module may read from them is in `modeling.md` of `{{skill:database-design}}`, loaded with
  {{capability:skill-tool}}.

Where each file goes and when one splits follow the contract's "Where code goes".

## In both architectures

- **The entry translates and nothing else**: it checks the format of the input, calls one operation, and
  turns the result into a response. HTTP, a queue, a command line, and a schedule are all entries.
- **Dependencies point one way.** The rules never import the entry, a request, or a response.
- **One error model in the whole repository**, the one the language favors. A refusal the caller can expect
  (not found, not allowed in this state) is told apart from a failure, and only the entry turns it into a
  status.
- **The place that starts the application wires it** and holds no rule.
- **Nothing exists for symmetry**: no empty layer, no interface with one implementation and no need, no
  file that only passes a call along.

## Neighbours

The contract an endpoint, a webhook, or an event offers is `{{skill:api-design}}`; the model and its
transactions, `{{skill:database-design}}`; the attacks on any of it, `{{skill:security-audit}}`; the
measurement of a slow path, `{{skill:performance-analysis}}`. Load the one the task touches with
{{capability:skill-tool}}.
