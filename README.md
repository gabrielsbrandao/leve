# Leve

Native Windows streaming with as little CPU and GPU cost as possible. Phase 0 is the project skeleton: the capture and encoder are not implemented yet.

Leve é um programa de transmissão para Windows, no espírito do OBS, feito para gastar pouca máquina. Esta fase só deixa o repositório, a arquitetura e um binário que compila. Ainda não há captura de tela, encode nem janela.

## Estado

- Linguagem: Rust, binário nativo, sem Electron.
- Encode previsto: hardware pela Media Foundation (NVIDIA, AMD e Intel), com software só na falta de placa.
- Documentação de trabalho: [docs/visao.md](docs/visao.md).
- Próximos passos: [docs/roadmap.md](docs/roadmap.md).

## Compilar

Requer o toolchain MSVC do Rust e o Visual Studio Build Tools com o compilador C++.

```powershell
cargo test
cargo run
```

`cargo run` imprime `leve 0.1.0`.

## Contas

O repositório é a fonte da verdade. GitHub e Notion se ligam ao Cursor por um login no navegador, sem token dentro deste código. O passo a passo está em [docs/contas.md](docs/contas.md).
