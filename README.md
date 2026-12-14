<img src="res/icon.svg" width="128" alt="">

# Superman Returns para PC

Port não oficial de Superman Returns (Xbox 360) para Windows, com a camada do port em **Rust** e otimizado para placas **NVIDIA**. O [ReXGlue SDK](https://github.com/rexglue/rexglue-sdk) transforma o código do console em um `.exe` nativo.

**O repositório não contém nenhum arquivo do jogo.** Você precisa da sua própria cópia.

## Estado

Em desenvolvimento. O começo do jogo funciona (cidade, voo, HUD e vídeos) a 30 FPS, o limite original, numa RTX 3050 6GB Laptop. O resto ainda não foi testado.

## Instalar

1. Baixe o [SupermanReturnsLauncher.exe](https://github.com/PeterMTPS/superman-returns-pc/releases/latest/download/SupermanReturnsLauncher.exe) e abra.
2. Escolha a sua ISO e clique em **Instalar**.

O launcher copia os arquivos da ISO, baixa o Clang e o ReXGlue (386 MB), compila e abre o jogo. Ocupa uns 3 GB. Se faltarem as ferramentas de C++ da Microsoft, ele oferece a instalação. Requer Windows 10/11 x64.

Para compilar o próprio launcher, com [Rust](https://rustup.rs): `cargo run --release` em `launcher/`.

## Controles

Controle de Xbox, ou teclado e mouse: WASD anda, mouse move a câmera, P (Y) decola e pousa, L (X) ataca, 3 (RB) é a supervelocidade e E (RT) usa o poder. As outras: Espaço = A, Backspace = B, Q = LT, 1 = LB, Enter = Start.

Num jogo novo, o tutorial libera os golpes e os poderes aos poucos.
