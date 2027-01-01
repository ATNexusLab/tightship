# Svelte

Written against Svelte 5.61. Read when the project depends on `svelte`. The references are the
[Svelte docs](https://svelte.dev/docs/svelte/overview) and the
[Svelte 5 migration guide](https://svelte.dev/docs/svelte/v5-migration-guide).

## Structure

With SvelteKit or Astro, the structure is in [`sveltekit.md`](sveltekit.md) or [`astro.md`](astro.md),
and this one does not apply. For Svelte alone, the docs [recommend
SvelteKit](https://svelte.dev/docs/svelte/getting-started) and set no folders. The tree starts from the
[Vite template](https://github.com/vitejs/vite/tree/main/packages/create-vite/template-svelte-ts), which
has `App.svelte` and `lib/`.

```text
src/
  main.ts
  App.svelte                  the router, when there is one
  routes/orders/
    OrdersPage.svelte
    OrderFilters.svelte       used by this screen only
  lib/
    features/orders/          only when several screens use it
      OrderStatus.svelte
      orders.svelte.ts        shared state, with runes
      orders-api.ts           data access
    components/Button.svelte  no subject of its own
```

- **A piece one screen uses sits beside it.** It moves to `lib/features/<subject>/` when a second screen
  of the subject uses it.
- **A module with runes ends in `.svelte.ts`**; one without them is a plain `.ts`.
- **An embedded widget with one screen** needs only `App.svelte` and `lib/`.

## Svelte 5 only

New code never uses Svelte 4 syntax, which still compiles in legacy mode and mixes badly with runes:

| Svelte 4 | Svelte 5 |
| --- | --- |
| `export let value` | `let { value } = $props()` |
| `$: total = a + b` | `let total = $derived(a + b)` |
| `$: { ... }` with side effects | `$effect(() => { ... })` |
| `on:click={handler}` | `onclick={handler}` |
| `createEventDispatcher` | a callback prop (`onsave`) |
| `<slot />`, named slots | `{#snippet}` and `{@render children()}` |
| `use:action` | `{@attach}` |
| stores for local state | `$state` |

## Runes

- **Derived values are `$derived`** (or `$derived.by` for a block), never `$effect` writing to a `$state`.
- **`$effect` is for the outside world**: the DOM, a third-party library, a subscription. It returns its
  cleanup, and it never runs on the server, so nothing a server render needs is computed in it.
- **`$state` is deeply reactive.** A large value only ever replaced uses `$state.raw`; a value handed to
  code outside Svelte (a library, `structuredClone`, a log) goes through `$state.snapshot`.
- **A prop the child writes back is `$bindable()`**; every other prop is read-only.
- **State shared between components lives in a `.svelte.js` or `.svelte.ts` module** as an object or a
  class with `$state` fields. A module cannot export a `$state` primitive that it reassigns.
- **Asynchronous `await` in markup and `$derived` is experimental** and is used only when the project
  turned on `experimental.async`.

## Templates

- **Every `{#each}` of a list that changes is keyed**: `{#each items as item (item.id)}`.
- **`{@html}` never receives user content.**
- **Motion uses Svelte's own tools**: `transition:`, `in:`, and `out:` with `svelte/transition`,
  `animate:flip` for a list that reorders, and `svelte/motion` (`Spring`, `Tween`) for a value that moves.
