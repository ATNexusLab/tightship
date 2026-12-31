# Sem o contrato

[English](without-the-contract.md) · Português

Com a opção `contract` desligada, a sessão deixa de carregar as regras do workflow. Toda skill e todo comando
continuam carregando e funcionando. Cada um traz as regras do seu próprio passo, então funciona igual com o
contrato desligado. A sessão perde as regras que toda tarefa precisa: as hard lines, como uma convenção cede
à sua decisão, as regras de código e de pronto, e as regras de memória. O agente passa a seguir o `AGENTS.md`
do seu repositório e o próprio julgamento.

Oito peças ainda apontam para o contrato em vez de repeti-lo:

| Peça | A que ela se refere | O que faz com o contrato desligado |
| --- | --- | --- |
| `bootstrap` | O contrato inteiro: o `AGENTS.md` que ela escreve complementa o contrato e nunca o repete | Escreve o mesmo `AGENTS.md`, que deixa de fora tudo o que o contrato cobre. Essas regras então não existem em lugar nenhum, a menos que você as adicione ao repositório |
| `delivery` | O que é estar pronto, a hard line de ações no Git e no host, e a regra de onde o código fica | Segue os mesmos passos e só faz commit quando você pede. O que é estar pronto passa a vir dos gates do seu repositório, e onde o código fica, do `AGENTS.md` dele e da prática do framework |
| `grilling`, `closeout` | A regra de onde o código fica | Continuam listando os arquivos e propondo divisões, pelo `AGENTS.md` do seu repositório e pela prática do framework |
| `backend-architecture` | A regra de onde o código fica | Continua escolhendo a arquitetura e os módulos. Onde cada arquivo fica passa a vir do `AGENTS.md` do seu repositório e da prática do framework |
| `code-audit` | As regras de comentários, de nomes e de organização, quando o seu repositório não tem as dele | Confere os nomes pelos cinco defeitos que ela lista, os arquivos e pastas pelos cinco pontos que ela cita, e os comentários só pela regra do seu repositório |
| `sprint`, `epic` | A regra sobre o que um pedido cobre, antes de um commit | Não têm regra própria sobre quando fazer commit; vale o padrão do seu harness |
