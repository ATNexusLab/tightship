# Source: the docs page, copied into code

The values are decided in `docs/product/design/tokens.md`, and the code holds a copy as CSS custom
properties. This keeps the docs first for a team that designs there, but the two copies drift; it suits a
prototype or a short project.

- **`tokens.md` lists every token** by layer with its DTCG path and type, its value in light and dark
  (colors in hex or `oklch()`), and where it is applied.
- **The code's copy has the same names** (`color.text.muted` is `--color-text-muted`) and is changed in
  the same commit as the page, never one without the other.
- **Before a delivery, the two are compared** token by token, and any difference is fixed in both.
