# Hardware

Uma mesma versão do Leve tem de funcionar em placas diferentes. A escolha acontece na máquina de quem transmite, na hora de abrir a sessão.

## Placa

A lista de adaptadores vem do DXGI. O fabricante sai do ID do vendor:

- NVIDIA: `0x10DE` — encoder NVENC
- AMD: `0x1002` — encoder AMF
- Intel: `0x8086` — encoder Quick Sync

Isso escolhe o tipo (`Nvenc`, `Amf`, `QuickSync`). Não escolhe um SDK separado de cada fabricante.

## Encode

O caminho previsto é a Media Foundation, que já expõe o encoder de hardware H.264 e HEVC instalado com o driver. O quadro entra como textura D3D11 no mesmo dispositivo da captura.

`TipoEncoder::Software` existe para a máquina sem encoder de hardware. É o último recurso: gasta CPU e não é o modo normal.

## Captura

A captura prevista é a Windows Graphics Capture, também sobre D3D11. O alvo da fase 2 é um monitor. Janela e jogo ficam para quando esse caminho estiver barato e estável.

## O que ainda não medimos

Não há número de CPU nem de GPU nesta fase. A fase 3 grava um arquivo local e é a primeira em que o custo da máquina passa a ser critério de aceite.
