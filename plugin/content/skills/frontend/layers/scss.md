# Sass (SCSS)

Written against Dart Sass 1.109. Read when the project depends on `sass`, with [`css.md`](css.md), whose
rules still hold underneath. The references are the
[Sass documentation](https://sass-lang.com/documentation/) and
[`@import` is deprecated](https://sass-lang.com/d/import).

## Modules

- **Files load with `@use` and re-export with `@forward`**, never `@import`, which is deprecated and will be
  removed. Each `@use` has a namespace (`@use 'tokens' as t;`), and a partial's private members start with
  `-` or `_`.
- **Built-in functions come from their modules**: `math.div($a, $b)` instead of `/` for division,
  `color.adjust` and `color.scale` instead of `lighten` and `darken`, `map.get` instead of `map-get`.
- **A project with deprecation warnings fixes them** with the official migrator (`sass-migrator module`),
  never by silencing them.

## Tokens

- **Sass variables exist only at build time.** A value that changes at run time (a dark theme, a user's
  accent color, a density setting) is a CSS custom property; Sass may generate the properties from a map,
  and components read `var(--...)`.
- **Breakpoints and repeated media queries are mixins** in one partial, so every component uses the same
  widths.

## Structure

- **Styles are scoped**: CSS Modules (`*.module.scss`) or the framework's scoped styles, or one root class
  per component (BEM) when neither is available.
- **Nesting stops at three levels**, and `&` builds modifiers (`&--active`), not long descendant chains.
- **`@extend` is not used across files**: it moves selectors far from where they were written. A shared
  pattern is a mixin or a component.
