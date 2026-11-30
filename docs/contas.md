# GitHub e Notion

Os dois vínculos são gratuitos. Nenhum token fica neste repositório. Cada um pede um login no navegador, feito por você.

## GitHub neste PC

O comando `gh auth login` liga o terminal à sua conta. Com isso, o agente cria o repositório, faz commit e envia o código como você.

1. GitHub.com, protocolo HTTPS, login pelo navegador.
2. Se não houver conta, o cadastro nesse fluxo também é gratuito.
3. O repositório público previsto se chama `leve`. Se a conta já tiver outro repositório com esse nome, o remoto fica `leve-stream`.

Há um segundo vínculo, opcional, em [cursor.com](https://cursor.com), em Integrations, no GitHub. Ele serve para agentes na nuvem. Não substitui o `gh auth login` desta máquina.

## Notion

O arquivo `C:\Users\gabri\.cursor\mcp.json` aponta para o servidor oficial `https://mcp.notion.com/mcp`. Esse arquivo não leva senha.

1. Abra Customize na barra lateral do Cursor.
2. Em MCP, ache Notion e clique em Connect.
3. Entre na conta e aceite o acesso.

Isso funciona no plano gratuito. A partir daí o agente lê e escreve páginas que você consegue ver. Token colado na configuração só existe nos planos Business e Enterprise; aqui não é necessário.

O Notion é espelho. Decisão de arquitetura continua sendo editada em `docs/`. Se a página e o arquivo divergirem, vale o arquivo.
