# tightship documentation

The docs of the tightship plugin. Every folder opens on its own `README.md`, on GitHub, in
VS Code, or on the local site.

The folders group the docs by reader ([ADR 0006](decisions/0006-docs-are-laid-out-by-reader.md)).

| Group | What it holds |
| --- | --- |
| [Product](product/README.md) | What the plugin must be: the [requirements](product/requirements/README.md), the [design](product/design/README.md), and the [roadmap](product/roadmap/README.md) with its sprints |
| [System](system/README.md) | How it is built: the [architecture](system/architecture/README.md) and the [data model](system/data-model/README.md) |
| [Specs](specs/README.md) | One closed spec per feature, grouped by epic — a record of its date, not rewritten when code moves on |
| [Decisions](decisions/README.md) | The architecture decision records |
| [Guides](guides/README.md) | Installing the plugin in each harness, and releasing it |

There is no `presentation/`: tightship is a developer plugin whose outside readers are developers and
adopters already served by the root `README.md` and [guides/install/](guides/install/README.md).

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
