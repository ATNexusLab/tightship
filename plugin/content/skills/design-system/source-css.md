# Source: CSS custom properties in the code

The tokens are written once, as CSS custom properties, in one file the app imports first
(`src/styles/tokens.css`, or the `@theme` block of a Tailwind 4 project, which creates the same
properties). Nothing generates them and nothing copies them.

- **Primitives and semantic tokens are both properties**; a semantic token points to a primitive
  (`--color-text-muted: var(--color-slate-500)`), and the dark theme redefines only the semantic ones,
  under the theme's selector or with `light-dark()`.
- **Names mirror the DTCG path** with dashes: `color.text.muted` is `--color-text-muted`.
- **Components read only semantic and component tokens.** A primitive read by a component is a missing
  semantic role.
- **`docs/product/design/tokens.md` explains, never repeats.** For each group it says the role of each
  token, where it is used, and what not to do, and it links to the file. It lists no values, so the two
  cannot drift.
