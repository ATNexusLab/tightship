# Go

The [official layout](https://go.dev/doc/modules/layout) recommends commands in `cmd/` and a server's
packages in `internal/`, and leaves the inside of `internal/` open. The rest here is what active servers
share.

## Layered

```text
cmd/server/main.go            reads the config, opens the database, wires, serves
internal/
  config/config.go
  server/
    routes.go                 every route in one place
    orders.go                 handlers, with their request and response types
    orders_test.go
  orders/orders.go            the rules, only when there is one
  model/order.go              the types the packages share
  store/
    orders.go                 the queries
    migrations/
```

- **With no rule, the handler calls the store**, as [miniflux](https://github.com/miniflux/v2) does.
- **By feature** is the alternative for a large system: `internal/orders/` holds its own handlers and
  queries, as in [openmeter](https://github.com/openmeterio/openmeter). Most servers read for this file
  group by layer.

## Names

- **A package is one short lowercase word, and its types do not repeat it**: `orders.Service`, never
  `orders.OrdersService`. `util`, `common`, `types`, and `interfaces` [say
  nothing](https://go.dev/wiki/CodeReviewComments#package-names).
- **A file is named by its subject**, and [no type needs a file of its
  own](https://google.github.io/styleguide/go/best-practices). The test sits beside it, as `orders_test.go`.
- **Errors live in the package that returns them.**
- **`pkg/` is not part of the official layout.** The repository that popularized it [says so
  itself](https://github.com/golang-standards/project-layout).

## A hexagonal module

```text
internal/payroll/
  payroll.go                  domain: types, rules, errors
  service.go                  operations, and the ports they call
  service_test.go
  payrollhttp/handler.go      adapter that drives
  payrollpg/store.go          adapter that is driven
```

- **The port is an interface in the package that calls it**, here `payroll`, and [never beside the
  implementation](https://go.dev/wiki/CodeReviewComments#interfaces). The adapter returns a concrete type.
- **`main` wires it with plain calls**: `payroll.NewService(payrollpg.NewStore(db))`.
- **The folder names have no consensus.** What repeats is the direction: the adapters import `payroll`,
  which imports neither. [ardanlabs/service](https://github.com/ardanlabs/service) is a maintained example.

## Splitting and exposing

- **A package splits by concept, never by size.** Two that are always imported together [are
  one](https://google.github.io/styleguide/go/best-practices), and an import cycle does not compile: it
  shows a cut in the wrong place.
- **A module exposes its capitalized names.** A nested `internal/orders/internal/` hides code from the other
  modules.
