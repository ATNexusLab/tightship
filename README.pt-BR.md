# [![tightship: ship it tied down](docs/product/design/brand/banner.svg)](https://github.com/ATNexusLab/tightship)

[English](README.md) · Português

[![License: MIT](https://img.shields.io/badge/license-MIT-5C6670?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/github/actions/workflow/status/ATNexusLab/tightship/rust.yml?style=flat-square&label=rust)](https://github.com/ATNexusLab/tightship/actions/workflows/rust.yml)
[![Scan](https://img.shields.io/github/actions/workflow/status/ATNexusLab/tightship/scan.yml?style=flat-square&label=scan)](https://github.com/ATNexusLab/tightship/actions/workflows/scan.yml)
[![Claude Code 2.1.295+](https://img.shields.io/badge/Claude%20Code-2.1.295%2B-FF5A1F?style=flat-square)](docs/guides/install/claude-code/README.pt-BR.md)
[![Cursor 3.25.6+](https://img.shields.io/badge/Cursor-3.25.6%2B-121212?style=flat-square)](docs/guides/install/cursor/README.pt-BR.md)
[![Antigravity CLI 1.4.0+](https://img.shields.io/badge/Antigravity%20CLI-1.4.0%2B-4285F4?style=flat-square)](docs/guides/install/antigravity-cli/README.pt-BR.md)
[![Codex 0.174.0+](https://img.shields.io/badge/Codex-0.174.0%2B-10A37F?style=flat-square)](docs/guides/install/codex/README.pt-BR.md)
[![Release](https://img.shields.io/github/v/release/ATNexusLab/tightship?include_prereleases&style=flat-square&label=release&color=121212)](https://github.com/ATNexusLab/tightship/releases)

**Um workflow para agentes de código com IA, do requisito ao release.**

O tightship carrega um processo de engenharia completo no seu agente de código. Toda mudança ganha uma issue
e uma spec. Os gates precisam voltar verdes, e um verificador precisa falhar ao tentar refutar a alegação de
pronto. Só então a mudança é entregue. Ele se instala como plugin nativo e guarda memória entre sessões e
máquinas.

## Por quê

No padrão, um agente de código escreve rápido e esquece tudo entre uma sessão e outra. Ele pula a spec e
dá o trabalho por pronto antes que alguém confira.

Times resolvem isso com processo: requisitos com ID, uma issue para cada mudança, gates que precisam passar,
revisão antes do commit. O tightship escreve esse processo uma vez e o carrega no agente. Quem trabalha
sozinho ganha o mesmo rigor que um time exigiria.

## O que vem junto

| Peça | O que faz |
| --- | --- |
| Contrato | Regras em toda sessão: como o agente planeja, escreve código, testa, lida com git e segredos, e o que conta como pronto |
| 12 comandos | Um por etapa: `/requirements`, `/bootstrap`, `/docs`, `/sprint`, `/spec`, `/epic`, `/closeout`; e para qualquer momento: `/audit`, `/pr-review`, `/handoff`, `/sync`, `/share` |
| 23 skills | Carregadas sob demanda: workflow, grilling, delivery, host do projeto, leitura de arquitetura, docs de projeto, diagramas, arquitetura de backend, design de API e de banco de dados, frontend, marca, design system, apps web instaláveis, engenharia de requisitos, escrita de spec, auditoria de código, auditoria de segurança, testes, performance, artefatos de produção, edição de prosa e escrita técnica |
| Verificador | Um subagente somente leitura que tenta refutar uma correção, um achado ou um "pronto" antes que você confie nele |
| Memória | Opcional. Notas curadas num repositório git seu, compartilhadas entre sessões, máquinas e harnesses |
| Status line | Opcional. Gravada nas suas configurações só enquanto você a deixa ligada |
| Atualização automática | Ligada, a menos que você a desligue. Cada release nova se instala sozinha, e a sessão seguinte avisa |

## Como uma mudança anda

A situação escolhe a sequência, e cada comando termina dizendo o próximo passo:

| Situação | Sequência |
| --- | --- |
| Projeto novo, sem código | `/requirements` → `/bootstrap` → `/docs` → `/sprint plan` |
| Repositório com código, fora do workflow | `/bootstrap` → `/requirements` → `/docs` → `/sprint plan` |
| Feature do sprint | `/spec` → `/epic` → grilling em cada issue → testes, código, gates → `/closeout` → você lê o diff → commit e PR quando você pedir |
| Correção ou ajuste | grilling → testes, código, gates → `/closeout` → você lê o diff → commit e PR quando você pedir |
| Mudança de requisito | `/requirements` com uma issue `requirement-change` → `/sprint plan` decide quando entra |
| Fim do sprint | `/sprint close`, depois o próximo `/sprint plan` |
| Doc que não bate mais com o que descreve | `/docs` com o seu grupo |

Cada doc tem um comando que o escreve: `/requirements` decide o que o produto deve ser, `/sprint` planeja,
`/spec` especifica uma feature ou uma decisão, `/docs` descreve o que existe e `/bootstrap` prepara o
repositório.

Todo requisito tem um ID. A spec cita os IDs que cobre. O épico e as sub-issues saem da spec. Todo commit e
todo pull request apontam para a sua issue. Nada é commitado até você pedir, depois de os gates
passarem com zero erros e zero avisos e de você ter lido a mudança.

## Início rápido

Execute o instalador para o Claude Code (2.1.295+), Cursor (3.25.6+, `agent` 2026.10.14+), Antigravity CLI
(1.4.0+), Codex (0.174.0+) ou qualquer combinação:

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/install.sh | sh
```

No Windows usando o PowerShell (5.1 ou 7):

```powershell
irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1 | iex
```

No `cmd`:

```bat
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1 | iex"
```

No Windows 11 com o Controle Inteligente de Aplicativos ligado, leia antes
[Windows e o Controle Inteligente de Aplicativos](docs/guides/install/README.pt-BR.md#windows-e-o-controle-inteligente-de-aplicativos).

O instalador detecta seus CLIs, pergunta onde instalar e quais opções ligar, e não grava nada antes de você
confirmar o resumo. Os guias de instalação ([Claude Code](docs/guides/install/claude-code/README.pt-BR.md),
[Cursor](docs/guides/install/cursor/README.pt-BR.md),
[Antigravity CLI](docs/guides/install/antigravity-cli/README.pt-BR.md),
[Codex](docs/guides/install/codex/README.pt-BR.md)) cobrem opções, atualizações, desinstalação e a
instalação manual.

### Instalação nativa, sem o instalador

Cada harness também instala o tightship sozinho. Aí as perguntas do instalador ficam de fora: as opções e
a status line se configuram como mostra a instalação manual de cada guia.

Claude Code, pelo catálogo de plugins ([guia](docs/guides/install/claude-code/install.pt-BR.md#instalação-manual)):

```sh
claude plugin marketplace add ATNexusLab/tightship
claude plugin install tightship@tightship
```

Antigravity CLI, pelo zip da release ([guia](docs/guides/install/antigravity-cli/install.pt-BR.md#instalação-manual),
com o passo do Windows):

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/tightship-antigravity-cli.zip -o /tmp/tightship.zip
unzip -q -o /tmp/tightship.zip -d /tmp/tightship
agy plugin install /tmp/tightship
rm -f ~/.gemini/config/plugins/tightship/hooks.windows.json
```

Cursor, como plugin local ([guia](docs/guides/install/cursor/install.pt-BR.md#instalação-manual));
recarregue a janela do editor depois, e ele aparece em Customize → Plugins:

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/tightship-cursor.zip -o /tmp/tightship.zip
mkdir -p ~/.cursor/plugins/local/tightship
unzip -q -o /tmp/tightship.zip -d ~/.cursor/plugins/local/tightship
```

## Harnesses

| Harness | Status | Marco |
| --- | --- | --- |
| Claude Code | Disponível | M1 |
| Cursor | Disponível | M2 |
| Antigravity CLI | Disponível | M3 |
| Codex | Disponível | M4 |

Cada peça é escrita uma vez em `plugin/content/`, que não cita nenhum harness. Um build em Rust a
transforma no formato de plugin nativo de cada harness
([ADR 0001](docs/decisions/0001-rust-build-and-tokenized-canonical-content.md)). Roda em macOS, Linux e
Windows.

## Build a partir do código

Você precisa do `rustup`, que instala o toolchain fixado na primeira chamada ao `cargo`, e do gitleaks
8.30.1 no `PATH`.

```sh
git clone https://github.com/ATNexusLab/tightship.git
cd tightship
cargo xtask build
claude --plugin-dir dist/claude-code
agent --plugin-dir dist/cursor
```

O build precisa de um arquivo `.identity-terms` na raiz. O [CONTRIBUTING.pt-BR.md](.github/CONTRIBUTING.pt-BR.md)
explica esse arquivo e lista todos os gates.

## Docs

O guia de instalação tem versão em português. O resto da documentação está só em inglês.

| Onde | O quê |
| --- | --- |
| [Guia de instalação (Claude Code)](docs/guides/install/claude-code/README.pt-BR.md) | Instalação, opções, atualizações, desinstalação, migração |
| [Guia de instalação (Cursor)](docs/guides/install/cursor/README.pt-BR.md) | Instalação, opções, atualizações, desinstalação |
| [Guia de instalação (Antigravity CLI)](docs/guides/install/antigravity-cli/README.pt-BR.md) | Instalação, opções, atualizações, desinstalação, migração |
| [Guia de instalação (Codex)](docs/guides/install/codex/README.pt-BR.md) | Instalação, revisão de hooks, opções, atualizações, desinstalação, migração |
| [Requisitos](docs/product/requirements/README.md) | A SRS versionada: cada requisito e seus critérios de aceite |
| [Arquitetura](docs/system/architecture/README.md) | O mapa do sistema, nas seções do arc42 com diagramas C4 |
| [Decisões](docs/decisions/README.md) | Os registros de decisão de arquitetura |
| [Roadmap](docs/product/roadmap/README.md) | Marcos, épicos e cobertura dos requisitos |
| [Design](docs/product/design/README.md) | A marca, a voz e os tokens |

## Contribuir

Issues e pull requests são bem-vindos. Leia o [CONTRIBUTING.pt-BR.md](.github/CONTRIBUTING.pt-BR.md) antes.
Reporte vulnerabilidades como o [SECURITY.pt-BR.md](.github/SECURITY.pt-BR.md) indica, nunca numa issue pública.
Todos seguem o [Código de Conduta](.github/CODE_OF_CONDUCT.pt-BR.md).

## Política de assinatura de código

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

O workflow de release assina o `tightship.exe` só quando o gera a partir deste repositório no GitHub Actions,
e só depois que um mantenedor aprova o pedido. A assinatura prova que o binário saiu desse build; ela não
revisa o código.

| Papel | Membros |
| --- | --- |
| Committers e revisores | [TheoOdawara](https://github.com/TheoOdawara) |
| Aprovadores | [TheoOdawara](https://github.com/TheoOdawara) |

**Privacidade.** O tightship não tem telemetria. Ele acessa a rede em três casos:

- O `tightship update`, e a checagem que roda sozinha enquanto `auto_update` está ligado
  (o padrão), baixam do GitHub Releases, e o GitHub vê o pedido nos termos da
  [Declaração de Privacidade do GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).
  Ponha `auto_update` como `false` para desligar a checagem automática.
- O `tightship vault sync` envia suas notas só quando você ou seu agente o
  rodam, e só para o remote Git que você configurou no vault.
- Quando seu agente pede uma verificação independente, o tightship abre a CLI de modelo do
  seu próprio harness, que envia o que lê ao provedor de modelo desse harness, como o próprio harness faz.

## Licença

[MIT](LICENSE) © ATNexusLab
