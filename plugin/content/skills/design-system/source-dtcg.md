# Source: a DTCG tokens file built by Style Dictionary

The tokens are written in a JSON file in the
[Design Tokens Format 2025.10](https://www.designtokens.org/TR/2025.10/) (`tokens/*.tokens.json`), and
[Style Dictionary](https://styledictionary.com/) generates what each platform reads: CSS custom properties,
Sass variables, a Tailwind `@theme`, Swift, or Kotlin. Use it when the same tokens feed more than one
platform or product.

- **The JSON is the only place a value is edited.** Each token has `$value` and `$type`; a semantic token
  is an alias (`"$value": "{color.slate.500}"`); a group can set `$type` for all its tokens.
- **Light and dark are two files of semantic tokens** over the same primitives, built into two outputs (or
  one CSS file with two selectors).
- **The generated files are build output.** They are either generated in the build and ignored by git, or
  committed with a check in the gates that regenerating them changes nothing. Nobody edits them by hand.
- **Style Dictionary is a development dependency**, configured in `style-dictionary.config.*`, with one
  script (`tokens:build`) that the dev server and the build both run first.
- **`docs/product/design/tokens.md` explains, never repeats**: the role of each group and where it is used,
  linking to the JSON.
