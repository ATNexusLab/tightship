# Rust

The language sets the modules and crates, and axum [recommends no application
structure](https://github.com/tokio-rs/axum/tree/HEAD/examples). The trees use axum and what active servers
share.

## Layered

```text
migrations/
src/
  main.rs                     only starts: config, database pool, serve
  lib.rs                      the module tree
  router.rs                   merges the routers and sets the state, once
  state.rs
  config.rs
  error.rs                    the error and its response
  handlers.rs
  handlers/orders.rs          router(), handlers, request and response types
  orders.rs                   the rules, only when there is one
  db.rs
  db/orders.rs                the queries
tests/orders.rs               through the public API
```

- **With no rule, the handler calls the query.** A service layer is the exception in the servers read for
  this file; [crates.io](https://github.com/rust-lang/crates.io) has none.
- **By feature** is the alternative for a large system: `src/orders.rs` declares `orders/handlers.rs` and
  `orders/queries.rs`.
- **Each `router()` returns `Router<AppState>`**, and only `router.rs` [calls
  `with_state`](https://github.com/tokio-rs/axum/blob/HEAD/axum/src/docs/routing/with_state.md).
- **In Actix Web** the folders are the same. Each module offers `configure(cfg: &mut web::ServiceConfig)`,
  which `App` [receives](https://actix.rs/docs/application/), and the state is `web::Data<T>`.

## Names

- **`orders.rs` beside `orders/`, not `orders/mod.rs`**: the reference [encourages
  it](https://doc.rust-lang.org/reference/items/modules.html). A project that already uses `mod.rs` keeps
  it, because mixing the two confuses.
- **Modules are in snake_case.** A layer is plural (`handlers`), and a file has the name of its resource.
- **Unit tests sit in the file they test**, and integration tests in `tests/`.

## A hexagonal module

```text
src/payroll.rs                declares the modules and re-exports what others use
src/payroll/
  domain.rs                   types, rules, errors
  service.rs                  operations
  store.rs                    port: a trait
  http.rs                     adapter that drives: router() and handlers
  postgres.rs                 adapter that is driven: implements the trait
```

- **The port is a trait the service receives as `Arc<dyn PayrollStore>`**, the option axum's example
  [recommends](https://github.com/tokio-rs/axum/blob/HEAD/examples/dependency-injection/src/main.rs) unless
  generics are needed. A trait with `async fn` [does not work with
  `dyn`](https://doc.rust-lang.org/reference/items/traits.html), so it takes `#[async_trait]`.
- **`main.rs` builds the adapter** and puts it in the state.
- **The names have no consensus.** What repeats is a trait on the inside and its implementation in another
  module or crate, as in
  [matrix-authentication-service](https://github.com/element-hq/matrix-authentication-service).

## Splitting and exposing

- **Start with one crate.** The book goes from modules to files, and extracts a crate [as the package
  grows](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html).
  A second binary or a second backend is a sign; one crate per layer from the start is not.
- **A module exposes what it re-exports**: private `mod queries;`, with `pub use` for the names others call.
