# Arquitetura

Três contratos, em `src/pipeline.rs`, separam o caminho do vídeo:

1. `Captura` entrega um `QuadroGpu`. Esse valor só identifica o quadro. Não contém pixels.
2. `Encoder` recebe o quadro e devolve um `PacoteCodificado`, de preferência sem tirar a imagem da GPU.
3. `Saida` grava o pacote em arquivo ou envia por RTMP.

```mermaid
flowchart LR
  captura[Captura GPU]
  encoder[Encoder de hardware]
  saida[Arquivo ou RTMP]
  ui[Interface leve]
  captura --> encoder --> saida
  ui -.-> captura
```

A interface não fica nessa fila. Ela lê estado e envia comandos por outro caminho. Captura e encode não esperam a janela desenhar.

Nada disso está implementado na fase 0. Os contratos compilam e têm teste com dobras em memória, para a forma não se perder quando a fase 1 começar.

O código de Windows fica, a partir da fase 1, atrás desses contratos. O resto do programa não chama DXGI nem Media Foundation direto.
