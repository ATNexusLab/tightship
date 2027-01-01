# Vue

Written against Vue 3.5. Read when the project depends on `vue`. The references are the
[Vue guide](https://vuejs.org/guide/introduction.html) and its
[API reference](https://vuejs.org/api/).

## Structure

With Nuxt or Astro, the structure is in [`nuxt.md`](nuxt.md) or [`astro.md`](astro.md), and this one does
not apply. For Vue alone, the docs set no folders beyond the names of components. The tree starts from
the one the official [create-vue](https://github.com/vuejs/create-vue) generates, with `views/`,
`router/`, `stores/`, and `components/`.

```text
src/
  main.ts
  App.vue
  router/index.ts
  views/OrdersView.vue        one per route
  features/orders/
    OrderFilters.vue
    useOrders.ts              composable: reads and writes
    ordersStore.ts            only when several screens share state
  stores/session.ts           state of the whole application
  components/BaseButton.vue   no subject of its own
```

- **A view's pieces start in `features/<subject>/`**, since the view has no folder of its own. The view
  composes them and reads the route.
- **A shared component with no subject [starts with `Base`, `App`, or
  `V`](https://vuejs.org/style-guide/rules-strongly-recommended.html#base-component-names)**, and never
  reads a store.
- **A component's name [has more than one
  word](https://vuejs.org/style-guide/rules-essential.html#use-multi-word-component-names)**, in
  PascalCase: `OrderFilters.vue`, never `Filters.vue`.
- **A small application may stay as it was generated**, with every component in `components/`.

## Components

- **New components use `<script setup lang="ts">`** with the Composition API. Props are typed with
  `defineProps<...>()`, events with `defineEmits<...>()`, and `v-model` with `defineModel()`.
- **A prop is never mutated.** A child that changes a value emits it, or exposes it through
  `defineModel()`.
- **Slots replace render props**, and a slot's props are typed with `defineSlots` when the component is
  shared.
- **Template refs use `useTemplateRef('name')`**, and ids for labels and ARIA come from `useId()`, which
  match between server and client.

## Reactivity

- **`ref` is the default.** `reactive` is kept for an object that is never replaced; destructuring a
  `reactive` object or a store loses reactivity, so it goes through `toRefs` or `storeToRefs`.
- **Destructured props stay reactive in the template**, but a watcher or a composable receives a getter
  (`watch(() => id, ...)`, `useThing(() => props.id)`), never the destructured value itself.
- **Derived values are `computed`**, never a `watch` that sets another `ref`. A `computed` has no side
  effects and never changes state.
- **A watcher that starts work cleans it up** with `onWatcherCleanup` (an `AbortController` for a
  request), so a fast change cannot let a stale response win.
- **Large data that is only replaced lives in `shallowRef`**, so Vue does not make every nested object
  reactive.

## Templates

- **`v-for` always has a `:key` from the data**, never the index of a list that changes.
- **`v-if` and `v-for` never sit on the same element.** Filter in a `computed`, or wrap the loop in a
  `<template>`.
- **`v-html` never receives user content.**
- **Transitions use `<Transition>` and `<TransitionGroup>`**, which also animate a list as items enter,
  leave, and move.

## Shared state

Shared state lives in a Pinia store (setup syntax), one store per subject. A store holds what several
screens share; a screen's own state stays in its component or a composable.
