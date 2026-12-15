---
folders:
  product/roadmap: work/roadmap
  specs: work/specs
---

# tightship documentation

The docs of the tightship plugin. Every folder opens on its own `README.md`, on GitHub, in
VS Code, or on the local site.

The folders group the docs by who reads them and how long each one lives
([ADR 0005](decisions/0005-docs-are-laid-out-by-audience-and-lifecycle.md)).

| Group | What it holds |
| --- | --- |
| [Product](product/README.md) | What the plugin must be: the [requirements](product/requirements/README.md) and the [design](product/design/README.md) |
| [System](system/README.md) | How it is built: the [architecture](system/architecture/README.md) and the [data model](system/data-model/README.md) |
| [Decisions](decisions/README.md) | The architecture decision records |
| [Work](work/README.md) | What the work planned and did: the [roadmap](work/roadmap/README.md) and its sprints, and the [specs](work/specs/README.md) |
| [Guides](guides/README.md) | Installing the plugin in each harness, and releasing it |

`assets/` holds the local site's stylesheets and scripts.

## Local site

```sh
uvx zensical==0.0.70 serve --open
```

It opens at `http://localhost:8000`, with a light and a dark theme. In VS Code, the `docs: serve` task runs
the same command. Clicking any image or diagram opens it full screen to zoom and pan.

Diagrams are `.drawio.svg` files in the `diagrams/` folder of the doc they illustrate. They open for
editing in draw.io desktop, or in VS Code with the draw.io extension the workspace recommends.

## Editor

The repository carries its setup for VS Code in `.vscode/`: Rust formats on save, clippy's diagnostics
show as you type, the `docs: serve` task is there, and the generated folders stay out of search and the
file watcher. VS Code offers its extensions when the folder opens.
