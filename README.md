# Superman Returns - port para PC

Port nativo da versão Xbox 360 de Superman Returns (title `454107ED`) para Windows, feito por recompilação estática com o [ReXGlue SDK](https://github.com/rexglue/rexglue-sdk) 0.14.0. O código PowerPC do `default.xex` vira C++ e é compilado como um `.exe` x64.

**O repositório não contém nenhum arquivo do jogo nem código gerado a partir dele.** Você precisa da sua própria cópia.

## Estado

Em desenvolvimento.

- [x] Gera e compila o executável nativo
- [x] Abre, carrega os dados, mostra vídeos, HUD, minimapa e legendas
- [ ] Cena 3D (aparece preta)
- [ ] Crash na thread de áudio durante a primeira cinemática

## Compilar

Requisitos: Windows 10/11 x64, Python 3, Visual Studio Build Tools com C++ e Windows SDK.

1. Extraia em `.tools/rexglue-sdk/` o [ReXGlue SDK 0.14.0 win-amd64](https://github.com/rexglue/rexglue-sdk/releases/tag/v0.14.0) (fica `.tools/rexglue-sdk/win-amd64/bin/rexglue.exe`).
2. Extraia em `.tools/llvm/` o [Clang 23.1.2 x86_64 windows-msvc](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.2) (fica `.tools/llvm/clang+llvm-23.1.2-x86_64-pc-windows-msvc/bin/clang++.exe`).
3. Extraia o jogo da sua ISO: `python tools/extract_iso.py "caminho\do\jogo.iso"`
4. Compile: `build.cmd`

O executável fica em `out/build/win-amd64/Release/superman_returns.exe`.

## Estrutura

| Caminho | Conteúdo |
| --- | --- |
| `superman_returns_manifest.toml` | Configuração da recompilação |
| `src/` | Código próprio do port: inicialização e correções |
| `tools/` | Extrator da ISO e teste automatizado |
| `generated/`, `game/`, `.tools/`, `out/`, `logs/` | Só na sua máquina, ignorados pelo Git |
