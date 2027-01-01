# Instalar o tightship no Codex

[English](README.md) · Português

Use a CLI do Codex 0.174.0 ou posterior. A memória também precisa do Git. O instalador verifica o
arquivo da versão, registra um marketplace local e habilita `tightship@tightship` pelo Codex. Veja
os resultados por sistema operacional e superfície na [matriz de suporte](../README.pt-BR.md#codex).

## Instalar e revisar os hooks

No macOS e no Linux:

```sh
curl -fsSL https://github.com/ATNexusLab/tightship/releases/latest/download/install.sh | \
  sh -s -- --harness codex
```

No Windows nativo, no PowerShell:

```powershell
& ([scriptblock]::Create((irm https://github.com/ATNexusLab/tightship/releases/latest/download/install.ps1))) `
  -Harness codex
```

Confira se `codex plugin list` mostra `tightship@tightship` habilitado. Abra uma sessão local do
Codex e revise os hooks de usuário do tightship em `/hooks` na CLI ou em **Settings → Hooks** no
app desktop. Após a aprovação, o hook de início fornece o contrato e o contexto do vault. O hook
de fim libera o uso da versão instalada pela sessão. Quando a revisão está pendente ou a política
bloqueia os hooks, o Codex os ignora. Abra uma nova sessão após aprová-los. Digite `$tightship:`
para escolher uma skill ou um comando, como `$tightship:handoff claim`.

No Windows, consulte o [Controle Inteligente de Aplicativos](../README.pt-BR.md#windows-e-o-controle-inteligente-de-aplicativos)
se o binário for bloqueado.

## Opções

Edite `tightship/options.toml` na pasta do Codex (`~/.codex` por padrão, ou `CODEX_HOME` quando
definida). Você também pode rodar o instalador novamente para mudar as opções. Ele preserva os
valores salvos das opções que você deixar sem especificar.

| Opção | Efeito |
| --- | --- |
| `contract` | Carrega o contrato de trabalho e o mapa do projeto. |
| `memory` | Carrega o contexto do vault para o escopo do projeto e adiciona um checkpoint na compactação. |
| `vault_folder` | Aponta para o seu vault Git. O instalador oferece `~/ai-memory` quando a memória está ativa. |
| `status_line` | Configura juntos o rodapé nativo da CLI e o título do terminal. |
| `auto_update` | Procura versões promovidas e prepara as atualizações verificadas. |
| `subscription_billing` | Diz que você paga por assinatura, e a estimativa de custo de um subagente mostra tokens; desligada, para cobrança por API, soma dólares. |

As cinco opções booleanas têm valor padrão `true`. A memória precisa do caminho do vault para
ler ou gravar notas. O instalador pode inicializar um vault ou usar o vault de outro harness.
Com o contrato desativado, você ainda pode invocar comandos e skills do fluxo. Com ele ativado,
`$tightship:contract` recarrega o texto habilitado sob demanda.

O rodapé mostra o saldo das janelas de 5 horas e semanal que o Codex informa, o contexto restante
e o modelo com seu nível de raciocínio. O título usa atividade, projeto e progresso das tarefas.
Ao desativar a opção, o tightship restaura as configurações anteriores que ainda controla para o
rodapé e o título, inclusive quando uma chave estava ausente. Depois de editar o arquivo, inicie
uma sessão para o hook aprovado sincronizar os ajustes e reabra a CLI para aplicá-los.

### Usar o fluxo sem o contrato

`$tightship:bootstrap` escreve as mesmas instruções do projeto com o contrato ligado ou desligado.
Essas instruções acrescentam regras do projeto e omitem as regras globais. Ao desativar o contrato,
as regras globais deixam de entrar na sessão. A skill manual `$tightship:contract` respeita a opção
e fica sem texto de contrato para carregar enquanto ela estiver desativada.

## Atualizar

Com a atualização automática ativa, o hook de início consulta o GitHub Releases. A próxima sessão
elegível ativa a versão preparada quando as sessões anteriores liberam a versão atual. As opções,
o caminho do vault e a aprovação dos hooks são preservados. A primeira sessão na nova versão
anuncia a atualização uma vez. Para atualizar à mão, feche as sessões locais do Codex e rode o
instalador da versão desejada.

O instalador para quando a versão que você instala já está lá com arquivos diferentes, como pode
acontecer com um build local. Desinstale antes, ou instale o build em um `CODEX_HOME` descartável.

## Desinstalar

Feche as sessões locais do Codex. Na pasta do Codex, leia `tightship/active-version` e encontre
o binário da sua plataforma em `tightship/releases/<versão>/bin/`. Copie-o para fora da pasta do
Codex, execute a cópia e passe o caminho da sua pasta do Codex. Por exemplo, com a pasta padrão:

```sh
/caminho/da/copia/tightship uninstall-local "$HOME/.codex"
```

```powershell
& 'C:\caminho\da\copia\tightship.exe' uninstall-local (Join-Path $HOME '.codex')
```

A desinstalação remove o marketplace, o plugin, os dois hooks de usuário e os dados de instalação
do tightship. Ela restaura os ajustes do terminal que ainda controla e preserva o vault e as demais
configurações do Codex. Repita o comando se a remoção falhar no meio do processo.

## Migração

Na primeira instalação no Codex, mantenha o vault que você já usa em outro harness e selecione o
mesmo `vault_folder`. Se você já copiou peças do fluxo do tightship manualmente para o Codex,
remova essas cópias e seus hooks depois de confirmar que a instalação nativa funciona. Preserve
suas instruções, skills, configurações e vault. Reabra o Codex e confira se as skills do tightship
aparecem uma vez e se a revisão mostra um único hook do tightship para cada um dos dois eventos.
