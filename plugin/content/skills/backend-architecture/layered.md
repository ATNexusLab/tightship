# Layered

Three roles, each with a file only when it has something to do:

| Role | Does | Never |
| --- | --- | --- |
| **Entry** (controller, router, handler) | Checks the format of the input, calls the next role, shapes the response | Holds a business rule |
| **Rules** (service) | Decides what the business allows, and coordinates the writes of one operation | Knows HTTP, a request, or a response |
| **Data access** (repository, or the ORM itself) | Reads and writes | Knows a rule or calls one |

## Open layers

- **With no rule, the entry calls data access directly.** A route that lists or saves a record needs no
  service that only repeats the call. When the framework's own structure brings the service, it stays.
- **The first rule creates the rule layer.** A rule is any decision beyond the format of a field: a
  condition on the state of a record, a calculation, a limit, a write that depends on another. It never
  starts in the entry "for now".
- **From then on, every path to that operation goes through the rule**, other modules, jobs, and commands
  included. Search for the callers that used data access directly and move them in the same change; one
  left behind skips the rule. The operations that still have no rule stay as they are.

## Data access

- **The ORM is enough** when the framework recommends using it directly. A repository of its own is worth
  it when the same query repeats, or when a query is long enough to hide the rule around it.
- **A query lives in one place.** The rule layer asks for what it needs by a name that says it
  (`overdueInvoices`). A join to another module's table to show, filter, or sort lives in the query of the
  module that needs it, and a rule of the other module is asked of that module.

## An outside service that may change

One interface for that service, named by its purpose (`payments`, not the vendor), and one implementation
for each vendor. The module stays layered: one interface does not make it hexagonal.

## Tests

A rule is tested through the rule layer, and a route with no rule through the route, against a real
database. A rule that can only be tested through many substitutes for the database is a sign to weigh
hexagonal for that module.
