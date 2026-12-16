# Svelte

Written against Svelte 5.61. Read when the project depends on `svelte`. The references are the
[Svelte docs](https://svelte.dev/docs/svelte/overview) and the
[Svelte 5 migration guide](https://svelte.dev/docs/svelte/v5-migration-guide).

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
