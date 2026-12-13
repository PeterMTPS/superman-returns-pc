<img src="res/icon.svg" width="128" alt="">

# Superman Returns para PC

Port não oficial de Superman Returns (Xbox 360) para Windows, com a camada do port em **Rust** e otimizado para placas **NVIDIA**. O [ReXGlue SDK](https://github.com/rexglue/rexglue-sdk) transforma o código do console em um `.exe` nativo.

**O repositório não contém nenhum arquivo do jogo.** Você precisa da sua própria cópia.

## Estado

Em desenvolvimento. O começo do jogo funciona (cidade, voo, HUD e vídeos) a 30 FPS, o limite original, numa RTX 3050 6GB Laptop. O resto ainda não foi testado.

## Instalar

O launcher, em `launcher/`, monta o jogo a partir da sua ISO: copia os arquivos, baixa o Clang e o ReXGlue (386 MB), traduz, compila e abre o jogo. Ocupa uns 3 GB.

Requisitos: Windows 10/11 x64 e [Rust](https://rustup.rs). Se faltarem as ferramentas de C++ da Microsoft, o launcher oferece a instalação.

```
cd launcher
cargo run --release
```

## Controles

Controle de Xbox, ou teclado e mouse: WASD anda, mouse move a câmera, Espaço = A, Backspace = B, L = X, P = Y, Q e E = gatilhos, Enter = Start.
