# FastAPI

The [official docs](https://fastapi.tiangolo.com/tutorial/bigger-applications/) leave the structure open and
show one example by file type, with `routers/`. The tree is by feature, as in the most followed [community
guide](https://github.com/zhanymkanov/fastapi-best-practices) and in
[Polar](https://github.com/polarsource/polar).

## Layered

```text
src/
  main.py                     creates the app and includes the routers
  config.py                   settings
  database.py                 engine and session
  orders/
    router.py                 routes
    schemas.py                Pydantic models of the request and the response
    models.py                 database tables
    service.py                the rules, only when there is one
    repository.py             queries, only when they repeat or hide the rule
    dependencies.py           what the routes receive through Depends, only when there is one
migrations/
tests/
  orders/test_router.py       mirrors src/
```

- **With no rule, the route uses the session directly**, as the [official
  template](https://github.com/fastapi/full-stack-fastapi-template) does.
- **By file type** is the alternative for a small application or a microservice: `app/routers/orders.py`, as
  in the official example. Large applications do it too, such as
  [mealie](https://github.com/mealie-recipes/mealie).

## Names

- **A file inside a feature has the name of its role only**: `orders/router.py`, never
  `orders/orders_router.py`.
- **`schemas.py` is Pydantic and `models.py` is the database.** Keep the two apart.
- **A file with a role of its own says what it does**: `exchange_rate_client.py`, `receipt_renderer.py`,
  never `utils.py`.
- **Background tasks go in `tasks.py`** inside the feature.
- **A file becomes a folder of the same name when it gathers several subjects**, never before.

## A hexagonal module

```text
src/payroll/
  domain.py                   plain Python: types, rules, errors
  operations.py               the use cases, which receive the ports
  ports.py                    Protocol classes
  dependencies.py             binds each port to its adapter, through Depends
  router.py                   adapter that drives
  schemas.py
  models.py                   database tables, which only the adapter imports
  sqlalchemy_payslips.py      adapter that is driven
```

- **A port is a `Protocol`, bound by a function the route receives with `Depends`.**
  [argilla](https://github.com/argilla-io/argilla) picks its search engine this way, and a test [replaces
  it](https://fastapi.tiangolo.com/advanced/testing-dependencies/) with `app.dependency_overrides`.
- **`domain.py` and `operations.py` never import FastAPI, Pydantic schemas, or the ORM.**
- **The names have no consensus.** Real applications declare ports only for what is outside, such as
  payments or search. A subject that grows turns its file into a folder.

## Exposing

- **Another module calls the service or the operation**, imported by module: `from src.orders import service
  as orders_service`. It never imports the other's `repository.py` or `models.py`, except for a relation
  between tables.
- **Two modules that import each other** show a cut in the wrong place.
