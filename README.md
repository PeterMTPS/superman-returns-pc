<img src="res/icon.svg" width="128" alt="">

# Superman Returns para PC

Port não oficial de Superman Returns (Xbox 360) para Windows, com a camada do port em **Rust** e otimizado para placas **NVIDIA**. O [ReXGlue SDK](https://github.com/rexglue/rexglue-sdk) transforma o código do console em um `.exe` nativo.

**O repositório não contém nenhum arquivo do jogo.** Você precisa da sua própria cópia.

## Estado

Em desenvolvimento. O começo do jogo funciona (cidade, voo, HUD e vídeos) a 30 FPS, o limite original, numa RTX 3050 6GB Laptop. O resto ainda não foi testado.

## Compilar

Requisitos: Windows 10/11 x64, Python 3, Rust (`x86_64-pc-windows-msvc`), Visual Studio Build Tools com C++ e Windows SDK.

1. Extraia o [ReXGlue SDK 0.14.0 win-amd64](https://github.com/rexglue/rexglue-sdk/releases/tag/v0.14.0) em `.tools/rexglue-sdk/`.
2. Extraia o [Clang 23.1.2 x86_64 windows-msvc](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.2) em `.tools/llvm/`.
3. Extraia o jogo da sua ISO: `python tools/extract_iso.py "caminho\do\jogo.iso"`
4. Compile: `build.cmd`

O jogo fica em `out/build/win-amd64/Release/superman_returns.exe`.

## Controles

Controle de Xbox, ou teclado e mouse: WASD anda, mouse move a câmera, Espaço = A, Backspace = B, L = X, P = Y, Q e E = gatilhos, Enter = Start.
