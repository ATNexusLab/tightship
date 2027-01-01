# Nuxt

Written against Nuxt 4.7. Read when the project depends on `nuxt`, after [`vue.md`](vue.md). The
references are the [Nuxt docs](https://nuxt.com/docs/4.x/getting-started/introduction), its
[data fetching guide](https://nuxt.com/docs/4.x/getting-started/data-fetching), and the
[upgrade guide](https://nuxt.com/docs/4.x/getting-started/upgrade).

## Structure

Nuxt [fixes the folders](https://nuxt.com/docs/4.x/directory-structure) and imports from them by itself,
so they stay by type, with the subject inside `components/`.

```text
app/
  app.vue
  pages/orders/index.vue
  components/
    orders/OrdersFilters.vue  used as <OrdersFilters>
    BaseButton.vue            no subject of its own
  composables/useOrders.ts    reads, and state with `useState`
  stores/orders.ts            only with Pinia
  layouts/
server/
  api/orders/index.get.ts     GET /api/orders
  utils/orders.ts             data access
shared/types/order.ts         what the app and the server both use
```

- **The app lives in `app/`**, and server code in `server/`. Code in `app/` never imports from `server/`;
  what both use goes in `shared/`.
- **A component's name [includes its
  folders](https://nuxt.com/docs/4.x/directory-structure/app/components)**, with a repeated word dropped,
  and the file carries the full name.
- **Only the top level of
  [`composables/`](https://nuxt.com/docs/4.x/directory-structure/app/composables)** and of `stores/` is
  scanned. A nested file is imported by hand.
- **A large system splits into [`layers/`](https://nuxt.com/docs/4.x/directory-structure/layers)**, one
  per area, each with a `nuxt.config.ts` and these same folders.
- **Configuration that differs by environment is `runtimeConfig`.** Only its `public` keys reach the
  browser.

## Data

- **Data a page renders is read with `useFetch` or `useAsyncData`**, which run on the server and hand the
  result to the client. `$fetch` called directly in setup runs twice, on the server and again in the
  browser; it is for event handlers and server code.
- **Navigation never waits for the data**: a read that is not needed for the page's first paint uses
  `lazy: true` (or `useLazyFetch`), and the page shows its skeleton while `status` is `pending`.
- **Every `useAsyncData` has an explicit key**, unique per request; calls that share a key share the same
  `data`, `error`, and `status`, and must use the same options. A shared read lives in one composable.
- **`data` is a shallow ref.** Replacing it updates the screen; mutating a nested field does not. Replace
  the value, or pass `deep: true` when the screen edits it in place. With no `default`, `data` starts as
  `undefined`.
- **A request's input is reactive.** Pass a getter or a ref (``useFetch(() => `/api/items/${id.value}`)``)
  so a change refetches, and never build the URL from a value that differs between server and client.

## State

- **State shared across components is `useState('key', ...)`** or a Pinia store. A `ref` declared at the
  top of a module is shared by every request on the server and leaks one user's data into another's page.
- **Code that needs the browser** runs in `onMounted`, inside `<ClientOnly>`, or in a `.client` plugin.

## Platform

- **Images use `<NuxtImg>`** from `@nuxt/image` when the project has it, with `sizes`.
- **Routes declare their middleware and layout** with `definePageMeta`; an auth check in route middleware
  is repeated on the server route, which is what protects the data.
