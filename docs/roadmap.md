# Roteiro

Cada fase só começa quando a anterior compila e o teste dela passa. O crate `windows` entra na fase 1, não antes.

1. Listar adaptadores DXGI e encoders de hardware da Media Foundation. Nenhum quadro é capturado.
2. Capturar um monitor para uma textura D3D11 e contar quadros, sem desenhar prévia na CPU.
3. Codificar esses quadros com o encoder de hardware e gravar um arquivo local. Medir CPU.
4. Enviar o mesmo pacote por RTMP para um destino de teste.
5. Janela nativa leve, em `egui` ou `iced`. A escolha fica para esta fase. A janela não entra no caminho do quadro.
6. Áudio por WASAPI, em loopback e pelo microfone.
7. Cenas e mais de uma fonte, só com o custo de uma cena já conhecido.
