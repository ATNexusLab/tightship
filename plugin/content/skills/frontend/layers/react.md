# React

Written against React 19.3. Read when the project depends on `react`. The references are
[react.dev](https://react.dev/reference/react) and its guide
[You Might Not Need an Effect](https://react.dev/learn/you-might-not-need-an-effect).

## Structure

With a framework or a router that has its own file, that file's structure applies and this one does not.
For React alone, [the docs take no position](https://legacy.reactjs.org/docs/faq-structure.html). The
tree keeps together what changes together, as [Bulletproof
React](https://github.com/alan2207/bulletproof-react/blob/master/docs/project-structure.md) does.

```text
src/
  main.tsx
  App.tsx                     providers and the router
  routes/orders/
    OrdersPage.tsx
    OrderFilters.tsx          used by this screen only
  features/orders/            only when several screens use it
    OrderStatus.tsx
    useOrders.ts              reads and writes of the subject
  components/Button.tsx       no subject of its own
```

- **A piece one screen uses sits beside it**, its hook and its data access included. It moves to
  `features/<subject>/` when a second screen of the subject uses it.
- **`components/` holds only what knows no subject.** `features/` never imports from `routes/`.
- **State stays with its owner**: in the component, in a hook beside it, or in a context in the subject's
  folder. Only what the whole application reads is provided in `App.tsx`.
- **No `index.ts` that re-exports a folder**: files are imported directly.

## State and effects

- **Derived values are computed during render**, never copied into state and synced by an effect. A value
  computed from props or state is a plain `const`; an expensive one is memoized only when measured, or left
  to the React Compiler when the project runs it.
- **An effect synchronizes with something outside React** (a subscription, a timer, the DOM, a widget). It
  never reacts to an event: what happens because the user clicked runs in the handler. Every effect that
  subscribes or starts work returns its cleanup.
- **Data is not fetched in a bare effect.** Use the project's data layer (its framework's loaders or Server
  Components, or TanStack Query). An effect that must fetch ignores the stale response on cleanup with an
  `AbortController`, or two fast changes show the older result.
- **State is replaced, never mutated.** Objects and arrays are copied (`{ ...item, done: true }`,
  `items.map(...)`, `toSorted()`); an update that depends on the previous value uses the updater form
  (`setCount((count) => count + 1)`).
- **When the React Compiler is on**, no `useMemo`, `useCallback`, or `memo` is added by hand; when it is
  off, they are added only where a profile shows a cost.

## Components

- **A component is never declared inside another**: its state resets on every render of the parent.
- **Keys are stable ids from the data**, never the array index of a list that can be reordered, filtered,
  or edited. A key changed on purpose resets a component's state, and that is the way to reset it.
- **`ref` is a prop** in React 19: no `forwardRef` in new code.
- **A context value is stable.** An object passed to a provider is memoized or built outside render; state
  that changes often lives in its own context so its readers alone re-render.
- **`&&` never renders a number.** `{count > 0 && <Badge />}`, never `{count && <Badge />}`, which shows `0`.

## Forms and actions

- **A form submits through an action.** `useActionState` holds the result and the pending state,
  `useFormStatus` gives a child button its pending state, and `useOptimistic` shows the expected result
  while the action runs, rolled back by React when it fails.
- **Inputs are controlled only when the screen reacts to each keystroke.** Otherwise the form reads its
  values on submit, with `defaultValue` for the initial value.

## Server rendering and hydration

- **Render is the same on server and client.** Nothing in render reads `window`, `localStorage`, the
  current time, or a random number; those run in an effect, or through `useSyncExternalStore` with a server
  snapshot. Ids for labels and ARIA come from `useId`, never from a counter.
- **Each async area has its own `Suspense` boundary** with a skeleton of its final size, and an error
  boundary that keeps the rest of the screen working.
