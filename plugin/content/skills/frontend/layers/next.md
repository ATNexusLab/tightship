# Next.js

Written against Next.js 16.5 with the App Router. Read when the project depends on `next`, after
[`react.md`](react.md). The references are the [Next.js docs](https://nextjs.org/docs/app), the
[version 16 upgrade guide](https://nextjs.org/docs/app/guides/upgrading/version-16), and
[Migrating to Cache Components](https://nextjs.org/docs/app/guides/migrating-to-cache-components).

## Structure

Next [leaves the organization open](https://nextjs.org/docs/app/getting-started/project-structure) and
fixes only the special files of `app/`. In a route's folder, only what `page` and `route` return is
public, so other files can sit there.

```text
src/
  proxy.ts                    only when there is one
  app/
    layout.tsx
    orders/
      page.tsx
      loading.tsx
      order-filters.tsx       used by this route only
  features/orders/            only when several routes use it
    order-status.tsx
    orders-data.ts            reads and writes, with `server-only`
    orders-actions.ts         `"use server"`
  components/button.tsx       no subject of its own
```

- **A piece one route uses sits beside its `page.tsx`**, its data access and actions included. It moves
  to `features/<subject>/` when a second route of the subject uses it.
- **Data access is a module of its own**, which checks permission and returns only what the screen needs:
  the docs [recommend this layer](https://nextjs.org/docs/app/guides/data-security#data-access-layer). An
  action stays thin and calls it.
- **A route group, `(shop)/`, exists for a shared layout** or a section of the site, and never changes
  the URL.
- **Without `src/`, the same folders sit at the root.** `proxy.ts` goes beside `app/`.

## Server and client

- **A component is a Server Component unless it needs the browser.** `"use client"` goes on the smallest
  leaf that has state, effects, or event handlers, never on a page or a layout to make an error go away.
  What a Client Component receives from the server is serializable: no functions, no class instances.
- **Secrets stay on the server.** Only `NEXT_PUBLIC_` variables reach the browser, and a module that must
  never ship to it imports `server-only`.
- **A Server Action is a public endpoint.** Each one checks the session and the user's permission, and
  validates its input with a schema, as an API route would. It returns a result the form shows; it does not
  throw for an expected refusal.
- **`params` and `searchParams` are promises**: they are awaited, or read with `use()` in a Client
  Component.
- **Request interception lives in `proxy.ts`**, which replaced `middleware.ts` in Next 16.

## Navigation never waits

- **Every route segment that loads data has a `loading.tsx`** with a skeleton of its final size, and a
  dynamic segment (`[id]`, `[slug]`) has its own, which may re-export the group's: the one at the root of a
  route group does not cover it, and under Cache Components the build fails with "encountered URL data
  during prerendering".
- **A page never awaits slow data at its top.** Each slow part is its own async component inside a
  `Suspense` with its skeleton, so the shell arrives at once and the parts stream in.
- **With TanStack Query**, the server starts the query without awaiting it (`void
  queryClient.prefetchQuery(...)`) and dehydrates pending queries as well
  (`shouldDehydrateQuery: (query) => defaultShouldDehydrateQuery(query) || query.state.status ===
  "pending"`). The component reads it with `useSuspenseQuery` inside a `Suspense`: `useQuery` renders the
  pending state on the server while the client already has data, and hydration fails.
- **A fixed redirect lives in `redirects` in `next.config.ts`**, not as `redirect()` in a page, which
  breaks the prerender.

## Cache Components

With `cacheComponents` on, Next prerenders a static shell for every route:

- **Request data sits inside `Suspense`.** A read of `cookies()`, `headers()`, `params`, `searchParams`, or
  uncached data outside a boundary fails the build; the boundary wraps the smallest part that needs it,
  never the whole page, which would give up the stream.
- **Shared data is cached with `"use cache"`** and its lifetime set with `cacheLife`, tagged with
  `cacheTag` so a mutation can refresh it. `cookies()` and `headers()` are never read inside a
  `"use cache"` scope: read them outside and pass the values in.
- **Route segment config (`dynamic`, `revalidate`) is not used**; `"use cache"` and `cacheLife` replace it.

## Platform

- **Images use `next/image`** with `sizes`, and `priority` only on the main image of the first screen.
  Fonts use `next/font`, which removes the layout shift of a late font.
- **Links are `next/link`.** A test of the running app waits for what the screen shows
  (`getByText(...).waitFor()`) or for the URL (`waitForURL`), never for `networkidle`: after a client
  navigation the router keeps prefetching and the network is never idle.
