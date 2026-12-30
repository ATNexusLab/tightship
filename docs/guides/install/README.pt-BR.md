# Onde o tightship roda

[English](README.md) · Português

Onde o tightship roda: uma linha por superfície de cada harness na sua máquina, com como o plugin chega lá e
quais das suas peças carregam. Uma peça que não carrega diz por quê.

| Harness | Superfície | Como chega lá | Contrato | Skills | Comandos | Hooks | Status line | Vault |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Claude Code | CLI¹ | O instalador, ou `claude plugin install` | Sim | Sim | Sim | Sim | Sim | Sim |
| Claude Code | App desktop | A mesma instalação da CLI: as sessões locais do app leem `~/.claude` | Sim | Sim | Sim | Sim | Não⁴ | Sim |
| Claude Code | Terminal do Zed¹ | A mesma instalação da CLI | Sim | Sim | Sim | Sim | Sim | Sim |
| Claude Code | Agent panel do Zed | A entrada `claude-acp` do registro | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) |
| Cursor | Editor | O instalador, ou uma cópia em `~/.cursor/plugins/local/` | Sim | Sim | Sim | Sim | Não⁵ | Sim |
| Cursor | CLI `agent`² | A mesma instalação do editor | Sim | Sim | Sim | Sim | Sim | Sim |
| Cursor | Terminal do Zed² | A mesma instalação do editor | Sim | Sim | Sim | Sim | Sim | Sim |
| Cursor | Agent panel do Zed | A entrada `cursor` do registro | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) |
| Antigravity | CLI³ | O instalador, ou `agy plugin install` | Sim | Sim | Sim | Sim | Sim | Sim |
| Antigravity | IDE | A mesma instalação da CLI: a IDE lê `~/.gemini/config/plugins/` | Sim | Sim | Sim | Sim | Não⁶ | Sim |
| Antigravity | App desktop | A mesma instalação da CLI: o app lê `~/.gemini/config/plugins/` | Sim | Sim | Sim | Sim | Não⁶ | Sim |
| Antigravity | Terminal do Zed³ | A mesma instalação da CLI | Sim | Sim | Sim | Sim | Sim | Sim |
| Antigravity | Agent panel do Zed | A entrada `antigravity-acp` do registro | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) | [Ainda não checado](https://github.com/ATNexusLab/tightship/issues/163) |

Numa linha de CLI, um `Sim` vem dos testes unitários e de integração, que rodam a CLI. O terminal do Zed roda
a mesma CLI, então a linha dele repete a da CLI. Nenhum teste roda um app desktop, uma IDE ou o agent panel
do Zed: ali, um `Sim` vem de uma sessão em uso, e uma célula ainda não checada aponta para a issue que a
acompanha.

1. Claude Code: `crates/xtask/tests/contract.rs` gera o contrato e seus hooks e os roda;
   `crates/xtask/tests/build/references.rs` gera as skills e os comandos;
   `crates/xtask/tests/install/claude_code.rs` instala o plugin, aplica a status line e cria o vault.
2. Cursor: `crates/xtask/tests/cursor_contract.rs` confere os hooks e roda o contrato;
   `crates/xtask/tests/build/cursor.rs` gera as skills, os comandos e o hook da status line;
   `crates/xtask/tests/install/cursor.rs` instala em `~/.cursor/plugins/local/`;
   `crates/tightship/tests/hook/start.rs` lê o vault. Nenhum teste roda os hooks do vault a partir do
   plugin gerado.
3. Antigravity: `crates/xtask/tests/antigravity_cli_contract.rs` roda os hooks do contrato;
   `crates/xtask/tests/build/manifest.rs` gera as skills e os comandos;
   `crates/xtask/tests/install/antigravity_cli.rs` instala e grava a status line;
   `crates/tightship/tests/hook/contract_part.rs` injeta as notas do vault. Nenhum teste desenha a status
   line a partir da pasta de configurações do Antigravity.
4. O app desktop do Claude Code não desenha status line: a aba Code dele substitui o terminal.
5. O editor do Cursor não tem status line: só a CLI `agent` lê `statusLine` em `~/.cursor/cli-config.json`.
6. O Antigravity documenta `statusLine` [só para a CLI](https://antigravity.google/docs/settings); a IDE e o
   app não desenham uma.

Superfícies web não têm suporte: claude.ai, claude.ai/code, os Cloud Agents do Cursor e os Remote Agents do
Antigravity. O tightship trabalha num checkout na sua máquina.

## Codex

O [instalador do Codex](codex/README.pt-BR.md) registra o marketplace local e os hooks de usuário.
Os resultados da CLI usam a versão **0.174.0**. As linhas do app desktop cobrem sessões locais
do Codex.

| Superfície | Instalação | Contrato | Skills | Comandos | Hooks | Vault | Rodapé da CLI | Título do terminal |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CLI no macOS | Instalador | Observado | Observado | Observado | Observado | Observado | Observado | Observado¹ |
| CLI no Linux | Instalador observado² | Observado² | Handoff observado² | Handoff observado² | Início observado² | Observado² | Configurado² | Configurado² |
| CLI no Windows nativo | Instalador PowerShell | Pendente² | Pendente² | Pendente² | Pendente² | Pendente² | Pendente² | Pendente² |
| App desktop no macOS | Instalação local do Codex a verificar | Pendente³ | Pendente³ | Pendente³ | Pendente³ | Pendente³ | N/A⁴ | N/A⁴ |
| App desktop no Windows | Instalação local do Codex a verificar | Pendente³ | Pendente³ | Pendente³ | Pendente³ | Pendente³ | N/A⁴ | N/A⁴ |
| Extensão de IDE | Plugins nativos indisponíveis⁵ | Indisponível⁵ | Indisponível⁵ | Indisponível⁵ | Indisponível⁵ | Indisponível⁵ | N/A⁴ | N/A⁴ |

1. A CLI no macOS mostrou o projeto e o indicador de atividade. A exibição do progresso ainda
   precisa de uma sessão com a ferramenta de plano. Com duas janelas de uso e 80 colunas,
   o rodapé coube em uma linha. Em 60 colunas, o nome do modelo passou para a segunda linha e
   os dois saldos continuaram legíveis.
   [Evidências da qualificação do Codex](https://github.com/ATNexusLab/tightship/blob/develop/harnesses/codex/probe/evidence.md)
2. Um contêiner Debian arm64 confirmou a instalação e remoção no Linux, as duas configurações
   nativas e uma sessão da CLI com um gravador em loopback. A sessão recebeu o contrato, o mapa
   e o índice das notas fixadas do vault e resolveu a skill de comando do handoff com seu
   argumento. Os demais comandos, a compactação e as duas exibições ainda precisam de testes
   com o candidato a release. Os testes do Windows exigem um ambiente nativo. Verifique o
   isolamento diretamente em produção nas duas plataformas.
3. A qualificação exige uma build do app e uma sessão local ao vivo em cada sistema. Registre
   a build do app separadamente da versão da CLI.
4. O tightship configura duas chaves da interface de terminal da CLI do Codex. O app e a extensão
   não exibem esse rodapé da CLI nem esse título de terminal.
5. A OpenAI documenta que a extensão de IDE não oferece suporte a plugins. As células se referem
   ao pacote do tightship, incluindo os hooks instalados e a integração com o vault.
   [Disponibilidade dos plugins no Codex](https://learn.chatgpt.com/docs/plugins#use-plugins-from-a-supported-surface)

## Windows e o Controle Inteligente de Aplicativos

O Controle Inteligente de Aplicativos do Windows 11 bloqueia programas sem assinatura, e o `tightship.exe`
ainda não é assinado. Enquanto ele bloqueia o binário, os hooks e a linha de status não fazem nada: desde a
1.4.1 eles terminam em silêncio, onde a 1.4.0 mostrava `SessionStart:startup hook failed` a cada sessão.
Para rodar o tightship, desligue o Controle Inteligente de Aplicativos em Segurança do Windows → Controle de
aplicativos e do navegador → Configurações do Controle Inteligente de Aplicativos.

As releases passam a ser assinadas quando a SignPath aprovar o projeto, com a SignPath Foundation como
editora; a política de assinatura de código, no
[README](https://github.com/ATNexusLab/tightship/blob/main/README.pt-BR.md#política-de-assinatura-de-código),
diz como elas são assinadas. Para conferir uma release, rode `Get-AuthenticodeSignature` em
`bin\windows-x64\tightship.exe` na pasta do plugin: um binário assinado responde `Valid`. O Controle
Inteligente de Aplicativos ainda pode bloquear um binário recém-assinado até ele ganhar reputação, e uma
release cuja assinatura falhou avisa isso nas notas. O `tightship update` não traz uma release para uma
máquina que bloqueia o binário, porque ele roda esse binário: atualize pela atualização de plugin do harness
ou pelo instalador.

Guias de instalação: [Claude Code](claude-code/README.pt-BR.md) · [Cursor](cursor/README.pt-BR.md) ·
[Antigravity CLI](antigravity-cli/README.pt-BR.md) · [Codex](codex/README.pt-BR.md).
