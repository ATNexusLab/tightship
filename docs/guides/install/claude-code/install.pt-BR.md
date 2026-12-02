# Instalação

[English](install.md) · Português

Instale o tightship com o instalador de um comando, ou adicione o catálogo e instale manualmente.

## Instalador de um comando

O instalador detecta seus CLIs, pergunta pelas suas opções, adiciona o catálogo do tightship, instala o
plugin e aplica as suas opções. Nada é gravado antes de você escolher Install no resumo.

No Linux e macOS:

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/install.sh | \
  sh -s -- --harness claude-code
```

No Windows usando o PowerShell:

```powershell
& ([scriptblock]::Create((irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1))) `
  -Harness claude-code
```

No `cmd`:

```bat
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "& ([scriptblock]::Create((irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1))) -Harness claude-code"
```

No Windows 11 com o Controle Inteligente de Aplicativos ligado, leia antes
[Windows e o Controle Inteligente de Aplicativos](../README.pt-BR.md#windows-e-o-controle-inteligente-de-aplicativos).

Sem `--harness`, a primeira pergunta lista todos os CLIs encontrados, então uma execução também pode instalar
o Cursor e o Antigravity CLI.

## Instalação manual

Adicione o catálogo do tightship, que é este repositório, e instale:

```sh
claude plugin marketplace add ATNexusLab/tightship
claude plugin install tightship@tightship
```

```text
✔ Successfully installed plugin: tightship@tightship (scope: user)
```

A instalação não pede nenhuma opção no shell. Defina as opções ao instalar com `--config`, ou no diálogo da
próxima sessão: veja [as opções](options.pt-BR.md).

## Confira

Rode `claude plugin list`. `tightship@tightship` aparece sem erro.

## Superfícies

Quais peças carregam em cada superfície está na [matriz de suporte](../README.pt-BR.md).

**CLI.** O instalador ou `claude plugin install`, como acima.

**App desktop.** As sessões locais dele leem `~/.claude`, então a instalação acima chega a ele sem passo
extra. Abra uma sessão local no seu checkout: todas as peças menos a status line carregam, checadas em
uso. A aba Code do app substitui o terminal, então ela não desenha `statusLine`.

O terminal do Zed é um terminal comum. Rode `claude` nele e cada peça funciona como em qualquer outro
terminal, sem passo além deste guia.

O agent panel do Zed, que roda o Claude Code pela entrada `claude-acp` do registro de agentes do Zed,
ainda não foi conferido ([#163](https://github.com/ATNexusLab/tightship/issues/163)). Até ser, rode o
Claude Code no terminal.
