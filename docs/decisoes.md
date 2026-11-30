# Decisões

## Rust

O programa é nativo, sem runtime para instalar e sem coletor de lixo no caminho da captura. No Windows, as APIs de gráfico e encode são acessíveis pelo crate `windows`.

## Sem navegador na interface

Electron e WebView gastam memória e CPU fora do vídeo. A janela, na fase 5, será desenhada por uma biblioteca Rust.

## Media Foundation para o encode

NVENC, AMF e Quick Sync aparecem como encoders de hardware do sistema. Um código só cobre as três placas. Um SDK de fabricante entra só se a Media Foundation não entregar o quadro sem cópia para a CPU.

## O repositório manda

`docs/` é a fonte da verdade. O Notion espelha essas páginas para leitura. Se os dois divergirem, vale o que está no Git.
