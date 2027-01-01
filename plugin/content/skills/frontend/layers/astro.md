# Astro

Written against Astro 7.5. Read when the project depends on `astro`, with the UI library file of each
framework its islands use, or [`html.md`](html.md) when it has none. The references are the
[Astro docs](https://docs.astro.build/en/getting-started/) and the
[upgrade guide](https://docs.astro.build/en/guides/upgrade-to/v7/).

## Structure

Astro [reserves only `src/pages/`](https://docs.astro.build/en/basics/project-structure/); `components/`,
`layouts/`, and `styles/` are conventions. Every supported file in `src/pages/` becomes a route, so a
page's pieces live outside it.

```text
src/
  pages/orders/index.astro    composes the page
  features/orders/
    OrderFilters.astro
    OrderChart.tsx            an island
    order-store.ts            state its islands share
    orders-data.ts            data access
  components/Button.astro     no subject of its own
  layouts/BaseLayout.astro
  styles/global.css
  content.config.ts           only when there is a collection
  actions/index.ts            only when there is an action, which needs an adapter
```

- **A page's pieces start in `features/<subject>/`**, since the page has no folder of its own for them. A
  site whose pages share most pieces needs only `components/`.
- **A file inside `src/pages/` that is not a route** [starts with
  `_`](https://docs.astro.build/en/guides/routing/#excluding-pages). Keep it for a rare case, such as a
  test.
- **Every action is exported from
  [`src/actions/index.ts`](https://docs.astro.build/en/guides/actions/#organizing-actions)**, which
  imports one file per subject, such as `actions/orders.ts`.
- **`public/` holds only what is served untouched**, such as `robots.txt`.

## Islands

- **A page ships no JavaScript by default.** A framework component becomes interactive only with a
  `client:` directive, and the directive is the lightest that works: `client:visible` for anything below
  the first screen, `client:idle` for something not urgent, `client:load` only for what must respond at
  once. A component with no directive renders to HTML and never runs in the browser.
- **An island receives serializable props.** Functions cannot cross into an island; state shared between
  islands lives in a small store module (nanostores), not in a parent `.astro` component.
- **Interaction that HTML can do stays HTML**: a menu with `popover`, a disclosure with `<details>`, a modal
  with `<dialog>`, with a few lines in a `<script>` instead of an island.

## Pages and data

- **Pages are static unless they say otherwise.** A page that needs the request renders on demand with
  `export const prerender = false`, and the project has an adapter.
- **A slow, personal part of a static page is a server island** (`server:defer`) with a fallback of its
  final size, so the page still arrives at once.
- **Content lives in content collections**, defined in `src/content.config.ts` with a schema, and read with
  `getCollection` and `getEntry`. `Astro.glob()` no longer exists; a file import uses `import.meta.glob()`.
- **Mutations go through Astro Actions** (`astro:actions`), which validate their input with a schema.

## Markup

- **`.astro` markup is strict**: an unclosed tag or an unterminated attribute is a build error, not a
  silent fix.
- **Whitespace between inline elements may collapse** when `compressHTML` is on: a space that must show
  between two inline elements is written explicitly (`{" "}`).
- **`set:html` never receives user content.**
- **Images use `<Image>` or `<Picture>` from `astro:assets`**, with `widths` and `sizes`. Page transitions
  use `<ClientRouter />`, which also keeps an island's state across pages with `transition:persist`.
