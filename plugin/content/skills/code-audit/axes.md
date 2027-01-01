# Axes

Each axis is a short checklist of the cases that most often hold a real defect. The lens skill is loaded
only when the area touches its surface for real; otherwise the checklist is enough.

## sec

Load `{{skill:security-audit}}` when the area changes authentication, authorization, a trust boundary that
takes outside input, secrets, uploads, or what runs in CI.

- A new or changed entry point: who can reach it, and is ownership checked per resource?
- Outside input reaching a query, a command, a path, markup, or an outbound request without the layer's
  parameterizing or escaping mechanism.
- A secret, token, or personal data in a response, a log, an error, or a committed file.
- Check-then-act on shared state without a lock or an atomic write.
- A rule that fails open when identity or a field is missing.

## perf

Load `{{skill:performance-analysis}}` when the area changes a query, a loop over data that grows with use,
concurrency, or a path the project marks as hot.

- A query or a call inside a loop (N+1).
- Work repeated per item that could run once.
- Unbounded reads: no limit, no pagination, a whole file or table in memory.
- Blocking I/O on a path that serves requests or the UI.

## arch

Load `{{skill:architecture-reading}}` when the area adds a module or changes a boundary that `AGENTS.md`
or an ADR governs.

- A dependency that crosses a boundary the repository forbids.
- Logic placed in a layer or module the repository assigns to another.
- A second mechanism for something the repository already does one way.

A departure the adopter decided is not a finding.

## maint

No lens. Concrete hazards that hurt the next change:

- real duplication of logic, not of shape;
- dead code the work left behind;
- a hidden side effect, or a name that contradicts what the code does;
- an abstraction with one caller, added by the work;
- a type-safety escape that breaks an invariant;
- a comment that contradicts the code, at Medium, because it misleads whoever changes the code next.

Comments are also checked against the comment rule in the repository's `AGENTS.md`, or the contract's when it
has none. Everything outside that rule goes into one Low finding for the whole audit, with each `path:line`.

Names the work added are checked the same way, against the repository's naming rule or the contract's, and go
into one Low finding of their own. Only five defects count: a technical term translated, a name invented where
the users have a word, a generic name, a long name where a short one is clear, and a name that repeats its
folder. A name the framework fixes is never a defect, and neither is one you would only
have picked differently.

A file or folder that fails the contract's "Where code goes", or the repository's own rule, is one Medium
finding each, placed by its path alone. It names the point that failed (role, subject, dependency, growth, or
reading) and the concrete harm to the next change; without both it is not a finding. Only what the work caused
counts, growing an already bad file included. The rest is *pre-existing*.

## Conditional lenses

Loaded only when the area touches the surface, for the cases they hold:

- an API contract (REST, SOAP, GraphQL, RPC, webhooks, events) → `{{skill:api-design}}`;
- a schema, a migration, or a query → `{{skill:database-design}}`;
- a backend module created or restructured, or a queue, a scheduled job, login, or logging →
  `{{skill:backend-architecture}}`;
- screens, components, forms, or client routing → `{{skill:frontend}}`;
- containers, build or release workflows, deploy config, or packaging → `{{skill:production-artifact}}`.
