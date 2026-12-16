+++
name = "design-system"
description = "Use when creating or changing a design system: tokens, color, type, spacing, motion, and the components that use them."
+++

# Design System

The design system turns the brand into values code can use, and the components every screen is built
from. A screen never decides a color, a size, or a duration on its own: it takes them from here. Each rule
is a convention; a decision the project records in its `AGENTS.md` replaces it.

**Scope.** This skill decides the tokens and the component set. What the brand says, to whom, and how it
looks comes first, from `{{skill:brand}}`; when the project has no brand description yet, load it with
{{capability:skill-tool}} before choosing colors or type. How a screen uses the components is
`{{skill:frontend}}`. Where the docs live is `{{skill:project-docs}}`.

## Where the tokens live

Ask the adopter which source the project keeps, with the cost of each, and record the answer in the
`AGENTS.md`. Then read the file of the choice:

| Source | Fits | Costs | Read |
| --- | --- | --- | --- |
| CSS custom properties in the code | a web product; any stack, with no tool | no export to native apps | [`source-css.md`](source-css.md) |
| A DTCG `tokens.json` built by Style Dictionary | the same tokens for web and native apps, or several products | a dependency and a build step | [`source-dtcg.md`](source-dtcg.md) |
| The docs page, copied into code by hand | a prototype, or a team that edits the docs first | two copies that drift apart | [`source-docs.md`](source-docs.md) |

## Token layers

Tokens come in three layers, and code reads only the last two:

1. **Primitives**: the raw palette and scales, named by what they are (`color.blue.600`, `space.4`).
2. **Semantic tokens**: the roles, named by use (`color.text.muted`, `color.surface.raised`,
   `color.action.primary`), each pointing to a primitive. Light and dark are two mappings of the same
   semantic names.
3. **Component tokens**, only where a component needs its own knob (`button.height.md`), pointing to
   semantic tokens.

Names follow the DTCG paths and types (`color`, `dimension`, `fontFamily`, `fontWeight`, `duration`,
`cubicBezier`, `shadow`) of the [Design Tokens Format 2025.10](https://www.designtokens.org/TR/2025.10/),
whatever the source.

## Color

- **Each brand color is a scale of 11 steps** (50 to 950), built in `oklch()` so that each step has an
  even lightness. Neutrals carry a touch of the brand's hue rather than pure grey.
- **The semantic roles are complete**: background, surface and raised surface, text and muted text,
  border, the primary action and the text on it, focus, and the four states (danger, warning, success,
  info), each with its text-on color. Every pair a screen will put together passes WCAG 2.2 AA (4.5:1 for
  text, 3:1 for large text, icons, and control borders); the contrast is computed, not judged by eye.
- **Dark mode is designed, not inverted.** Surfaces get lighter as they rise, saturated colors are toned
  down, and every pair is checked again.

## Type

- **At most two families**, one for headings and one for text, or one family in several weights. Each is
  chosen for the brand's personality and for the languages and numbers it must set (tabular figures for
  data).
- **A modular scale** (a ratio of 1.2 to 1.333 from a 16 px body) gives the sizes; each size comes with its
  line height and weight as one token (`text.body`, `text.title`), so a size never ships without them.
- **Body text is at least 16 px on phones**, with lines of 45 to 75 characters.
- **Fonts load without shifting the layout**: self-hosted or through the framework's font loader, with
  `font-display: swap` and a fallback adjusted to the same metrics.

## Space, size, and shape

- **Spacing is a 4 px scale** (4, 8, 12, 16, 24, 32, 48, 64), and the space inside a group is smaller than
  the space between groups.
- **Controls share heights** (for example 32, 40, and 48 px), and the touch size of every control is at
  least 44 px.
- **Radius and elevation are small scales** (three or four steps each). Nested corners follow the outer
  radius minus the padding between them.

## Motion

- **Durations are tokens**: 150 ms for small state changes, 200 to 250 ms for a panel or a popover, and
  never above 400 ms for anything the user waits on.
- **Easings are tokens**: a standard ease-out for things that enter, an ease-in for things that leave, and a
  spring for pieces that slide between positions (a segmented control, a tab indicator).
- **Reduced motion has its mapping**: under `prefers-reduced-motion: reduce`, durations drop to zero or to a
  plain fade.

## Components

- **The set is built before the screens**: button, icon button, link, field, textarea, select, checkbox,
  radio, switch, segmented control, tabs, badge, avatar, card, list row, table, dialog, sheet, popover,
  menu, toast, tooltip, skeleton, and the empty and error states. A screen that needs another adds it
  here first.
- **Each component documents its states**: default, hover, focus, active, disabled, loading, and invalid
  where they apply, and its variants and sizes as props.
- **A component library is a base, not the design**: when the project builds on one, its components are
  restyled with the project's tokens; the library's default look never ships.
- **One icon family**, at one stroke width, sized from the type scale.

## Not looking generic

A design system that takes every default looks like every other generated interface. Before calling the
look done, check it against the brand's personality, and replace each of these unless the brand asks for
it: a purple or blue-to-violet gradient, the same sans-serif for every role, cards with a large shadow and
a large radius everywhere, glass and blur as decoration, a centered hero over three feature cards, emoji
used as icons, and stock gradients behind text. The brand's own color, type, shape, and one memorable
detail (an illustration style, a texture, a way of drawing data) are what make it its own.

## The docs

The tokens and the components are documented in `docs/product/design/`, as `{{skill:project-docs}}`
sets, in the form the chosen source asks for.
