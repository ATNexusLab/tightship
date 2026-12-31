# JavaScript Microframeworks

Express, Elysia, Hono, Fastify, and others with little structure of their own. Start from the common tree,
and apply the row of the project's framework, which wins where they differ.

## Layered

```text
src/
  server.ts                   opens the port
  app.ts                      creates the application and mounts each feature
  config.ts                   the environment, validated
  db/                         connection, tables, migrations
  middleware/                 what several features use
  modules/
    orders/
      routes.ts               paths and handlers
      schemas.ts              format of the request and the response
      service.ts              the rules, only when there is one
      repository.ts           queries, only when they repeat or hide the rule
      routes.test.ts
```

- **By feature** is what [Node.js Best
  Practices](https://github.com/goldbergyoni/nodebestpractices/blob/master/sections/projectstructre/breakintcomponents.md)
  recommends and most of the Fastify and Hono applications read for this file do. By type (`controllers/`,
  `services/`) is the alternative for a small one, and the one the Express applications read for it follow.
- **`app.ts` never opens the port**, so a test imports the application without a server.

## What changes in each framework

| Framework | Routes and handlers | The rest |
| --- | --- | --- |
| Express | `routes.ts` exports [a `Router`](https://expressjs.com/en/guide/routing.html). The handlers go to `controller.ts` when they are more than a line or two | The docs [set no structure](https://expressjs.com/en/starter/faq.html) |
| Elysia | `index.ts` holds an Elysia instance, which [is the controller](https://elysiajs.com/essential/best-practice): no controller class receives the `Context` | `model.ts` holds the schemas, not the database. The folder is `modules/orders/` in the 1.x docs and [`routes/orders/`](https://next.elysiajs.com/essential/best-practice) in the 2.0 ones, with `libs/` and `plugins/` for what features share |
| Hono | [One file per resource](https://hono.dev/docs/guides/best-practices), with the handlers beside the routes. When they grow, `index.ts` and `handlers.ts` | `app.route()` mounts each one |
| Fastify | [`routes/orders/index.ts`](https://github.com/fastify/fastify-cli/blob/main/templates/app-ts/src/routes/README.md), a plugin that `@fastify/autoload` loads, with the folder as the path | `plugins/` holds what is shared, exposed as decorators. The [official demo](https://github.com/fastify/demo) keeps a feature's repository in `plugins/app/<feature>/` |

Koa and the others follow the common tree and their own docs.

## Names

- **Inside a feature's folder, a file has the name of its role only**: `orders/service.ts`, never
  `orders/orders.service.ts`.
- **A feature with several subjects splits by subject before it splits by role**: `orders/refunds/` with its
  own `routes.ts` and `service.ts`, and what the subjects share at the root of `orders/`. A role gets a
  folder only when one subject has several files of it.
- **In a folder by role, it has the subject and the role**: `services/orders.service.ts`.
- **A file that is no layer says what it does**: `csv-exporter.ts`, never `utils.ts`.

## A hexagonal module

```text
src/modules/payroll/
  domain.ts                   plain TypeScript: types, rules, errors
  close-payroll.ts            operation, which receives the ports as arguments
  ports.ts                    interfaces
  routes.ts                   adapter that drives
  schemas.ts
  sql-payslips.ts             adapter that is driven
  index.ts                    builds the adapters, joins them to the operations, and exports the routes
```

- **A port is a plain interface, and the binding is a function call**: `closePayroll({ payslips:
  sqlPayslips(db) })`. These frameworks need no container.
- **With several files in one part, it becomes a folder**: `domain/`, `operations/`, `adapters/`.
- **The names have no consensus.** Real applications declare ports in places, such as storage:
  [lufin](https://github.com/VityaSchel/lufin/tree/main/backend/src/storage) has the interface, two
  adapters, and an `index.ts` that picks one.

## Exposing

- **No framework here defines it.** Another feature calls the service or the operation, never the repository,
  and never writes to the tables. A project that wants it checked uses an import rule of its linter.
