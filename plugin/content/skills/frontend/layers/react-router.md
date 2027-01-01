# React Router

Written against React Router 8.5. Read when the project depends on `react-router`, after
[`react.md`](react.md). The references are the [React Router docs](https://reactrouter.com/home) and its
[page on modes](https://reactrouter.com/start/modes).

## Structure

The tree is for framework mode, which the project uses when it has `@react-router/dev`. In declarative
and data modes the routes are declared in code, and the tree of [`react.md`](react.md) applies.

The docs fix [`app/routes.ts`](https://reactrouter.com/start/framework/routing) and `app/root.tsx`, and
leave the other folders open.

```text
app/
  root.tsx
  routes.ts                   each URL and the file that serves it
  routes/orders/
    route.tsx                 loader, action, and component
    order-filters.tsx         used by this route only
  features/orders/            only when several routes use it
    order-status.tsx
    orders-data.server.ts     data access, server only
  components/button.tsx       no subject of its own
```

- **A file is a route only when `routes.ts` names it**: `route("orders", "routes/orders/route.tsx")`. A
  project that uses `flatRoutes()` follows its [file name
  convention](https://reactrouter.com/how-to/file-route-conventions) instead.
- **A piece one route uses sits beside its `route.tsx`**, its data access included. It moves to
  `features/<subject>/` when a second route of the subject uses it.
- **`.server` in a file's name** makes the build fail when [code that reaches the
  browser](https://reactrouter.com/api/framework-conventions/server-modules) imports it.
- **Remote data lives in the loader**, and a mutation in the action. State a user would share lives in
  the URL.
