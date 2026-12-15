# Local docs site

Internal docs are read locally, never deployed: whoever can clone the repo runs the site. A public
documentation site, if the project has one, is a separate config and folder and never mixes with this
one.

- **Generator: Zensical** (MIT, the successor to Material for MkDocs). It builds the sidebar from the
  folders and uses each folder's `README.md` as the section page.
- `zensical.toml` at the repo root, copied from this skill's `zensical.toml` with its `<…>` filled: the
  light and dark schemes the reader toggles, both in the product's colors, the brand's logo and favicon,
  and the site's own stylesheets and scripts.

- **The site uses the product's colors and logo.** Copy `docs-theme.css` from this skill to
  `docs/assets/stylesheets/` and fill each scheme with the values of `product/design/tokens.md`. The logo
  is the brand version that reads on both themes. A project with no interface keeps the Zensical defaults
  and drops the logo and favicon lines.
- **One command opens the site:** `uvx zensical==<version> serve --open`, on `http://localhost:8000`, with
  the latest stable version from PyPI pinned. `docs/README.md` says it, and the editor setup the bootstrap
  writes, `.vscode/tasks.json` or `.zed/tasks.json`, runs the same command as its `docs: serve` task.
- **Every image opens in a viewer.** Clicking an image or a diagram on any page opens it full screen;
  the scroll wheel zooms at the cursor, dragging pans, a double click fits it back and Esc closes. A
  diagram readable only at column width is not delivered. Copy `image-viewer.js` from this skill to
  `docs/assets/javascripts/` and `image-viewer.css` to `docs/assets/stylesheets/`, and put its three
  strings in the language of the docs.
- **The docs export to PDF.** A header button opens the navigation as a checkbox tree, with shortcuts
  for this page, its section, and all docs, and keeps the last choice; export prints the chosen pages in
  order, in the light scheme, with a cover and contents. Copy `pdf-export.js` and `pdf-export.css` from
  this skill to the viewer's folders, and put the strings atop `pdf-export.js` in the language of the docs.
- **Both themes are verified.** On the served site, in light and in dark: the brand colors, every page's
  text and links, the logo, each diagram on its white card, the viewer — click, zoom, drag, fit,
  close — and the export dialog. A palette with no `media` ignores the system theme, so a browser
  forced dark still shows light: switch with the site's own toggle and confirm
  `body[data-md-color-scheme]` is `slate`.
- **`docs/README.md` is the home page.** A `docs/index.html` takes `/` from it and leaves the reader on
  a page with no sidebar and no search: it never exists.
- **Every folder the home page links to has its own `README.md`.** A link to a folder without one is a
  404 on the site, even though GitHub lists the folder.
- **A hand-written HTML page under `docs/` references nothing outside `docs/`.** The site serves only
  `docs_dir`, and it does not follow symlinks: an image or a stylesheet that lives elsewhere is copied
  next to the page, or drawn inline.
- **Before handing docs over, crawl the built site:** every page, every link, anchor and image, in a
  browser. `zensical build` reporting no issues does not cover the hand-written HTML pages.
- The build output `site/` is in `.gitignore`. `zensical new` also generates `.github/workflows/docs.yml`,
  a deploy workflow: never keep it.
