# TanStack Router

Written against TanStack Router 1.172 and TanStack Start 1.170. Read when the project depends on
`@tanstack/react-router`, after [`react.md`](react.md). The references are the [TanStack Router
docs](https://tanstack.com/router/latest/docs/framework/react/overview) and the [TanStack Start
docs](https://tanstack.com/start/latest/docs/framework/react/overview).

## Structure

The docs recommend [file-based
routes](https://tanstack.com/router/latest/docs/framework/react/routing/file-based-routing), in
`src/routes/`, and leave the other folders open. With routes declared in code, the tree of
[`react.md`](react.md) applies.

```text
src/
  router.tsx
  routeTree.gen.ts            generated, never edited
  routes/
    __root.tsx
    orders/
      index.tsx               /orders
      $orderId.tsx            /orders/42
      -order-filters.tsx      used by this folder only
  features/orders/            only when several folders use it
    order-status.tsx
    orders-queries.ts         reads and their cache keys
    orders.functions.ts       server functions, with Start
    orders.server.ts          data access, with Start
  components/button.tsx       no subject of its own
```

- **A file beside a route [starts with
  `-`](https://tanstack.com/router/latest/docs/framework/react/routing/file-naming-conventions)**, or the
  build warns that it exports no route. The prefix on a folder excludes everything in it.
- **A piece one route folder uses stays there.** It moves to `features/<subject>/`, without the prefix,
  when another folder uses it.
- **With Start, [`.functions.ts` holds the server
  functions](https://tanstack.com/start/latest/docs/framework/react/guide/server-functions#file-organization)**,
  which any file may import, and `.server.ts` holds what only they call.
- **The URL's state is declared in the route**, with `validateSearch`, and read with `useSearch`.
