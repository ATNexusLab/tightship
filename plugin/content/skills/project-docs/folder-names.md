# Folder names in the docs' language

Folder and file names follow the language of the docs, and the terms the market uses in English stay in
English. Names carry no accent; the site's menu shows the accents, through `nav` in `zensical.toml`. A name a
tool or a standard fixes (`README.md`, `CHANGELOG.md`) is never translated.

## The map

`folders`, in the front matter of `docs/README.md`, maps each path of the structure to the repository's own
name for it, both relative to `docs/`:

```yaml
---
folders:
  presentation: apresentacao
  product: produto
  product/requirements: produto/requisitos
  system: sistema
---
```

- It lists every path whose name differs, and is left out when none does.
- A path with no entry takes the name of its closest mapped folder: with `product: produto`,
  `product/roadmap/sprints/` is `docs/produto/roadmap/sprints/`.
- The skills and commands write the English names. Read the map before opening or writing any of those paths.
- `tightship docs check` follows it, and reports a name that does not exist under `docs/` and a key that is
  not a path of the structure. Pages and folders a project names itself, such as `guides/<subject>/`, get no
  entry.

## Portuguese

| Path | Portuguese name |
| --- | --- |
| `presentation/` | `apresentacao/` |
| `presentation/scope.md` | `apresentacao/escopo.md` |
| `presentation/features.md` | `apresentacao/funcionalidades.md` |
| `presentation/how-it-works.md` | `apresentacao/como-funciona.md` |
| `presentation/technical-sheet.md` | `apresentacao/ficha-tecnica.md` |
| `presentation/manual/getting-started.md` | `apresentacao/manual/primeiros-passos.md` |
| `presentation/manual/environments.md` | `apresentacao/manual/ambientes.md` |
| `product/` | `produto/` |
| `product/processes/` | `produto/processos/` |
| `product/requirements/` | `produto/requisitos/` |
| `product/requirements/functional/` | `produto/requisitos/funcional/` |
| `product/requirements/non-functional/` | `produto/requisitos/nao-funcional/` |
| `product/requirements/overview.md` | `produto/requisitos/visao-geral.md` |
| `product/requirements/business-rules.md` | `produto/requisitos/regras-de-negocio.md` |
| `product/requirements/glossary.md` | `produto/requisitos/glossario.md` |
| `product/requirements/permissions.md` | `produto/requisitos/permissoes.md` |
| `product/requirements/open-questions.md` | `produto/requisitos/questoes-abertas.md` |
| `product/design/brand/` | `produto/design/marca/` |
| `product/design/pages/` | `produto/design/telas/` |
| `product/roadmap/estimation.md` | `produto/roadmap/estimativas.md` |
| `system/` | `sistema/` |
| `system/architecture/` | `sistema/arquitetura/` |
| `system/architecture/building-blocks/` | `sistema/arquitetura/blocos/` |
| `system/architecture/runtime/` | `sistema/arquitetura/cenarios/` |
| `system/architecture/concepts/` | `sistema/arquitetura/conceitos/` |
| `system/architecture/deployment.md` | `sistema/arquitetura/implantacao.md` |
| `system/architecture/risks.md` | `sistema/arquitetura/riscos.md` |
| `system/data-model/` | `sistema/modelo-de-dados/` |
| `system/data-model/access-patterns.md` | `sistema/modelo-de-dados/padroes-de-acesso.md` |
| `system/data-model/storage.md` | `sistema/modelo-de-dados/armazenamento.md` |
| `decisions/` | `decisoes/` |
| `guides/` | `guias/` |
| any `diagrams/` | `diagramas/` |

Every other name of the structure stays as it is: `manual/`, `design/`, `tokens.md`, `roadmap/`, `sprints/`,
`specs/`, and `assets/` with its folders.

## Any other language

The agent proposes the names, and the adopter confirms them before a folder is created.
