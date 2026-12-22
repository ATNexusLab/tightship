# The `product/design/` docs

The brand and every screen are documented here, and each one shows on the docs site itself. A project
with no interface says so in one line in `docs/README.md`, and has no `product/design/`.

- **The tool is the team's.** `design/README.md` names the tool the repo adopted, as its `AGENTS.md`
  records it, and the index of what follows. Before defining or changing the brand, load `{{skill:brand}}`
  with {{capability:skill-tool}}; before changing the tokens or the components, `{{skill:design-system}}`.
- **`brand/`** — the brand description, the brand book, and the logo, banner and every other brand asset.
  A copy the app ships lives in the app's own folder; this one is documentation.
- **`tokens.md`** — every token by layer (color, type, spacing, radius, shadow, motion), named by its
  DTCG path (`color.accent`, `font.display`) with its DTCG type, where it is applied, and the path of the
  token source the project chose in `{{skill:design-system}}`. It lists values only when that source is
  the docs page itself; otherwise it links to the source. The docs site's `docs-theme.css` carries the
  values the site needs, and whoever changes a token changes both.
- **`pages/<feature>/<page>.md`** — one screen: the image exported from the design tool, embedded in the
  page, at phone width before desktop, then its specification — areas and what each is responsible for,
  states, and the tokens it uses. Its components follow ISO 9241-161, and the page names any it departs
  from and why. A page that exists only as an HTML file to open is not documented: the
  HTML, when the tool produces one, sits next to the page as its source, and the image is what the site
  shows. A feature's spec links its pages.
