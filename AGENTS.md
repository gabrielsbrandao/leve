# Leve — instruções para o agente

Leia [docs/visao.md](docs/visao.md), [docs/arquitetura.md](docs/arquitetura.md) e [docs/roadmap.md](docs/roadmap.md) antes de alterar código.

- O objetivo é transmitir no Windows gastando pouco CPU e GPU.
- Captura entrega um quadro na GPU. Não copie pixels para a CPU para pré-visualizar ou compor.
- Encode preferencial: hardware, pela Media Foundation. x264 só sem encoder de hardware.
- A interface não usa Electron, WebView nem navegador embutido, e não bloqueia captura nem encode.
- Não adicione o crate `windows` antes da fase 1.
- Se a arquitetura mudar, atualize `docs/` na mesma alteração.
- A fonte da verdade é este repositório. O Notion é espelho.
- Não grave token, senha ou segredo em arquivo versionado.
