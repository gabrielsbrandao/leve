# Visão

Leve é um programa de transmissão para Windows. A meta não é repetir todas as funções do OBS: é sair ao ar, ou gravar, gastando o mínimo de CPU, GPU e memória.

O quadro nasce na GPU, é codificado de preferência na própria placa e segue para um arquivo ou para um servidor RTMP. A janela, quando existir, só observa e manda comandos.

## O que esta fase entrega

Um repositório público, a arquitetura escrita e um binário Rust que compila. Não há captura, encode, áudio nem interface.

## O que o Leve recusa

- Electron, WebView ou qualquer navegador no caminho do vídeo.
- Copiar o quadro para a memória da CPU só para desenhar uma prévia ou compor.
- Um processo extra de interface que a captura precise esperar.
- Dependência de um servidor pago para transmitir. O destino é o ingest gratuito da Twitch ou do YouTube, direto do PC.
