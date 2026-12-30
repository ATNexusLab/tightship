# Tailwind CSS

Written against Tailwind CSS 4.3. Read when the project depends on `tailwindcss`, with [`css.md`](css.md),
whose rules still hold underneath. The references are the [Tailwind docs](https://tailwindcss.com/docs)
and the [v4 upgrade guide](https://tailwindcss.com/docs/upgrade-guide).

## Configuration in CSS

- **Tailwind 4 is configured in CSS.** The stylesheet starts with `@import "tailwindcss";`, the design
  tokens are declared in `@theme` (which also creates their CSS variables), extra sources are listed with
  `@source`, a custom variant is `@custom-variant`, and a custom utility is `@utility`. A
  `tailwind.config.js` is not added to a v4 project.
- **Tokens come from the theme, not from arbitrary values.** `bg-primary` and `p-4` read the design
  system; `bg-[#3b82f6]` or `p-[13px]` bypass it and are used only for a one-off the theme cannot express.
- **Dark mode follows the design system's choice**: the default `dark:` variant follows the system
  preference; a site with its own toggle declares `@custom-variant dark (&:where(.dark, .dark *));`.

## Classes

- **A class name is a complete string in the source.** Tailwind finds classes by reading the files, so
  `bg-${color}-500` produces nothing; map each case to a full class (`{ danger: 'bg-red-500', ... }`).
- **Stacked variants apply left to right.** In `[&_svg]:hover:enabled:scale-110` the `:hover` and
  `:enabled` land on the `svg`, which is never enabled, so the rule never matches. A parent's state comes
  before the child selector: `enabled:hover:[&_svg]:scale-110`.
- **`hover:` applies only on devices that can hover** in v4, so a tap leaves no stuck hover state; a state
  that touch users need is never behind `hover:` alone.
- **Spacing between siblings uses `gap`** on a flex or grid parent rather than `space-x-*` and
  `space-y-*`, which break with hidden or wrapped children.
- **Components are the unit of reuse.** A repeated set of classes becomes a component with its variants as
  props; `@apply` is kept for styling markup the project does not render (content from a CMS).

## Merging classes

- **A component that accepts `className` merges it with `tailwind-merge`** (usually through a `cn()`
  helper with `clsx`), so the caller's class replaces the component's conflicting one instead of both
  applying in source order.
- **A font size also sets the line height.** `tailwind-merge` treats `text-[24px]` and `leading-none` as a
  conflict and keeps the last: a caller passing `text-[24px]` drops the component's `leading-none`. Pass
  both together (`text-[24px] leading-none`) or use the slash form (`text-[24px]/none`).
- **Variants of a component are declared once**, as a map or with `cva`, never assembled from strings at
  each call site.
