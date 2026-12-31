# SvelteKit

Written against SvelteKit 3.5. Read when the project depends on `@sveltejs/kit`, after
[`svelte.md`](svelte.md). The references are the [SvelteKit docs](https://svelte.dev/docs/kit/introduction)
and [Migrating to SvelteKit 3](https://svelte.dev/docs/kit/migrating-to-sveltekit-3).

## Structure

The docs fix [the project's folders](https://svelte.dev/docs/kit/project-structure) and [recommend
colocation](https://svelte.dev/docs/kit/routing#Other-files): what one route uses goes in its folder, and
what several use goes in `src/lib`. How `lib` is organized is left open.

```text
src/
  env.ts                      the environment variables
  hooks.server.ts             only when there is one
  routes/orders/
    +page.svelte
    +page.server.ts           load and form actions
    OrderFilters.svelte       used by this route only
  lib/
    features/orders/          only when several routes use it
      OrderStatus.svelte
      orders.svelte.ts        shared state, with runes
      orders-data.server.ts   data access, server only
    components/Button.svelte  no subject of its own
```

- **Only files that start with `+` are routes.** Any other file in the folder is ignored by the router.
- **`.server` in a file's name, or a `server/` folder outside `routes/`**, makes the build refuse the
  import in [code that reaches the browser](https://svelte.dev/docs/kit/server-only-modules).
- **`load` and actions call the data access**, which one route keeps beside its `+page.server.ts` until a
  second route needs it.
- **A layout group, `(app)/`, exists for a shared layout**, and never changes the URL.

## SvelteKit 3

- **There is no `svelte.config.js`.** Kit's options, the adapter included, are passed to the `sveltekit()`
  plugin in `vite.config.ts`.
- **`$lib` is gone.** Shared code is imported as `#lib/...`, mapped by `imports` in `package.json`
  (`"#lib/*": "./src/lib/*"`), with the file's extension in the import.
- **`tsconfig.json` extends `"$app/tsconfig"`**, which `svelte-kit sync` writes.
- **Page state comes from `$app/state`** (`page`, `navigating`), not from `$app/stores`. A full reload of
  the data is `refreshAll()`; shallow routing uses `goto` with its options.

## Loading

- **A `load` that reads secrets or the database is `+page.server.ts`**; one that only calls public APIs
  may be `+page.ts`, which also runs in the browser.
- **Navigation never waits for slow data.** A server `load` returns the fast data awaited and the slow data
  as an un-awaited promise, which streams; the page renders it with `{#await}` and a skeleton of its final
  size.
- **`load` uses the `fetch` it receives**, which keeps cookies, works on the server, and avoids a second
  request on hydration.
- **Dependencies are explicit**: a load that should refresh after a mutation declares `depends('app:key')`,
  and the mutation calls `invalidate('app:key')`.

## Forms

- **A mutation is a form action** in `+page.server.ts`, progressively enhanced with `use:enhance`: it works
  without JavaScript, and with it the page updates in place. The action checks the session and validates its
  input; a refusal returns `fail(status, data)`, which the page shows next to the fields.
- **Remote functions are experimental** and are used only when the project turned them on.

## Platform

- **State never lives in a module at the top level of server code**: it is shared by every request. Per
  request state goes in `event.locals`, set in `hooks.server.ts`.
- **Environment variables are declared in `src/env.ts`** with `defineEnvVars`, each with a schema that
  validates it, and [imported from](https://svelte.dev/docs/kit/environment-variables) `$app/env/private`
  on the server. Only one marked `public: true` reaches the browser, through `$app/env/public`. The
  `$env/*` modules are deprecated.
