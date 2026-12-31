# NestJS

Nest recommends [one folder per module](https://docs.nestjs.com/first-steps), and `nest g resource` creates
it. Inside, the docs fix the file names and leave the ORM and any further layer open.

## Layered

```text
src/
  main.ts
  app.module.ts
  config/
  common/                               guards, filters, pipes that several modules use
  orders/
    orders.module.ts
    orders.controller.ts
    orders.controller.spec.ts
    orders.service.ts
    orders.repository.ts                queries, only when they repeat or hide the rule
    dto/create-order.dto.ts
    entities/order.entity.ts
test/orders.e2e-spec.ts
```

- **The service is part of Nest's structure**, and stays even while it only calls the ORM.
- **The ORM's own repository is enough** when it has one, as TypeORM does. With one that has none, such as
  Drizzle, the docs [show a `*.repository.ts`](https://docs.nestjs.com/data/drizzle#custom-repositories) as
  a provider.
- **By type for the whole application** (`controllers/`, `services/`) is rare:
  [immich](https://github.com/immich-app/immich) does it, and most of the others read for this file have a
  folder per feature, such as [Docmost](https://github.com/docmost/docmost).

## Names

- **`<name>.<role>.ts`, in kebab-case**: the module's files take its name in the plural
  (`orders.service.ts`), and a DTO or an entity is singular (`create-order.dto.ts`). The suffix repeats the
  folder because the framework's generator does.
- **An entity stays [in its module](https://docs.nestjs.com/data/typeorm)**, never in a central folder of
  entities.
- **A guard, a pipe, or a filter lives in the module that uses it**, and moves to `common/` when a second
  one does.
- **A unit test sits [beside its class](https://docs.nestjs.com/fundamentals/testing)** as `.spec.ts`, and
  an end-to-end test goes in `test/`.
- **A folder for a role** (`controllers/`, `services/`) appears inside a module only when that role has
  several files.

## A hexagonal module

```text
src/payroll/
  payroll.module.ts                     binds each port to its adapter
  domain/
    payslip.ts                          plain TypeScript: rules
    payslip.repository.ts               port: an abstract class
  application/close-payroll.use-case.ts operation
  infrastructure/
    payroll.controller.ts               adapter that drives
    dto/close-payroll.dto.ts
    typeorm-payslip.repository.ts       adapter that is driven
    payslip.entity.ts                   the ORM record
```

- **The port is an abstract class**, because an interface [does not exist at
  runtime](https://docs.nestjs.com/fundamentals/custom-providers) and Nest needs a token to inject. The
  module binds it: `{ provide: PayslipRepository, useClass: TypeOrmPayslipRepository }`. An interface with a
  `Symbol` token also works, and asks for `@Inject()` at each use.
- **The use case carries `@Injectable()`, and the domain imports nothing from Nest.**
- **The names have no consensus.** `domain`, `application`, and `infrastructure` are what repeats, and large
  applications use ports only in places, such as Docmost for storage. [Domain-Driven
  Hexagon](https://github.com/Sairyss/domain-driven-hexagon), the best-known example, warns that it does not
  suit an application with few rules.

## Exposing

- **What the module lists in `exports` [is its public part](https://docs.nestjs.com/modules).** Another
  module imports the module and injects what it exports, never a provider registered twice.
- **No `index.ts` that re-exports a module's classes**: the docs [advise against
  it](https://docs.nestjs.com/fundamentals/circular-dependency), because it creates import cycles.
- **`@Global()` is for infrastructure**, such as the configuration or the database, never for a feature.
