# CSS

Read on every project with a web interface, alone or under [`tailwind.md`](tailwind.md) or
[`scss.md`](scss.md). The reference is [MDN's CSS](https://developer.mozilla.org/en-US/docs/Web/CSS).
A feature newer than the browsers the project supports goes inside `@supports`, with a fallback that still
works.

## Tokens and the cascade

- **Design tokens are custom properties** (`--color-primary`, `--space-4`), read with `var()`, from the
  source the design system chose. A raw color, size, or duration in a component is a token that is missing.
- **Light and dark come from one set of names.** The page declares `color-scheme: light dark`, and each
  color token changes value under the theme's selector or with `light-dark()`.
- **The order of the cascade is explicit** with `@layer` (reset, tokens, base, components, utilities), so a
  utility wins without `!important`.
- **Specificity stays low and flat**: classes, never ids, in a selector; `:where()` around a base style
  that any class should override.

## Layout

- **Flexbox for a line, grid for two dimensions**, and `gap` for the space between items.
- **Logical properties** (`margin-inline`, `padding-block`, `inset-inline-start`) instead of left and right,
  so a right-to-left language works.
- **`clamp()` for type and spacing** that grow between two sizes; container queries (`@container`) for a
  component that lives in places of different widths.
- **Nesting is native CSS** and is kept shallow.

## Motion

- **Transitions name their properties** (`transition: background-color 200ms, transform 200ms`), never
  `transition: all`, and animate `transform` and `opacity` rather than size or position.
- **An element that appears animates from `@starting-style`**, and one that leaves (a popover, a dialog)
  keeps its exit animation with `transition-behavior: allow-discrete` on `display` and `overlay`.
- **`@media (prefers-reduced-motion: reduce)`** turns motion into an instant change or a fade.

## Details

- **Focus is styled with `:focus-visible`**, never removed with `outline: none` alone.
- **Colors are written in `oklch()`**, which keeps lightness even across a palette; mixtures use
  `color-mix()`.
- **Text wraps well**: `text-wrap: balance` on headings, `text-wrap: pretty` on paragraphs,
  `overflow-wrap: anywhere` where long words or URLs appear.
