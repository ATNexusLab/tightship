# GraphQL

## Schema

- **The schema follows what the screens need**, never the tables. Exposing the database makes every
  column a promise.
- **A field is nullable unless it can never fail.** A failure in a non-null field erases its parent, and
  may erase the whole answer.
- **Each mutation has one input type and one payload type of its own**, so either grows without breaking
  the other.
- **The schema evolves with no version**: a field is added, the old one gets `@deprecated` with what
  replaces it, and it leaves only when no operation asks for it.

## Errors

The [official guide](https://graphql.org/learn/error-handling/) splits them in two.

- **What the user can cause is in the result**, one entry per problem:

  ```graphql
  type CreateUserPayload {
    user: User
    userErrors: [UserError!]!
  }

  type UserError {
    code: UserErrorCode!
    message: String!
    field: [String!]
  }
  ```

- **The rest is in the top-level `errors`**: a system failure, an invalid query, a missing sign-in. The
  identifier is `extensions.code`, and the correlation ID goes beside it. The spec [reserves
  `extensions`](https://spec.graphql.org/draft/#sec-Errors) for this, and any other new key may conflict
  with a later version.
- **An error that carries data of its own takes a union**, such as the quantity left in stock:
  `union CheckoutResult = Order | OutOfStock`. The client then has a default branch for a type it does
  not know. Both forms may live in one schema.

## The cost of a query

The client writes the query, so one request can ask for the whole database.

- **Depth, breadth, aliases, batch size, and cost are limited** before the query runs. Rate limits count
  cost, not requests.
- **Resolvers batch their reads**, as a [data loader](https://graphql.org/learn/performance/) does.
  Without it, a list of 50 products with their brands is 51 queries.
- **A search across several tables has its filters and sort keys typed in the schema**, and is planned as
  one query, not as nested resolvers.

## Security

- **Permission is checked on every field that needs it**, in the rule layer the resolver calls. The same
  record is reached by many paths, and a check on one leaves the others open.
- **An API that serves only the project's own clients accepts only their operations**: a list of [trusted
  documents](https://graphql.org/learn/security/), with introspection off in production. Turning
  introspection off protects nothing by itself.
- **A public API keeps introspection on** and relies on the limits above.

## Contract

**The schema file is the contract**, committed even when code generates it, and CI compares it with the
previous one.
