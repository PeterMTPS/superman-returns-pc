# Superman Returns - port para PC

Port nativo da versão Xbox 360 de Superman Returns (title `454107ED`) para Windows, feito por recompilação estática com o [ReXGlue SDK](https://github.com/rexglue/rexglue-sdk) 0.14.0. O código PowerPC do `default.xex` vira C++ e é compilado como um `.exe` x64.

O código próprio do port é escrito em **Rust** (`rust/`): correções, escolha da placa de vídeo, ritmo das threads e áudio. O C++ em `src/` só liga essa camada ao SDK. O jogo recompilado também é C++, mas é gerado na sua máquina e não entra no repositório.

**O repositório não contém nenhum arquivo do jogo nem código gerado a partir dele.** Você precisa da sua própria cópia.

## Estado

Em desenvolvimento.

- [x] Gera e compila o executável nativo
- [x] Abre, carrega os dados, mostra vídeos, HUD, minimapa e legendas
- [x] Cena 3D: cidade, Superman, trânsito e voo. Média de 29,3 FPS em 4 minutos de jogo (o limite original é 30) numa RTX 3050 6GB Laptop
- [x] Crash na thread de áudio durante a primeira cinemática

## Compilar

Requisitos: Windows 10/11 x64, Python 3, Rust (`x86_64-pc-windows-msvc`), Visual Studio Build Tools com C++ e Windows SDK.

1. Extraia em `.tools/rexglue-sdk/` o [ReXGlue SDK 0.14.0 win-amd64](https://github.com/rexglue/rexglue-sdk/releases/tag/v0.14.0) (fica `.tools/rexglue-sdk/win-amd64/bin/rexglue.exe`).
2. Extraia em `.tools/llvm/` o [Clang 23.1.2 x86_64 windows-msvc](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.2) (fica `.tools/llvm/clang+llvm-23.1.2-x86_64-pc-windows-msvc/bin/clang++.exe`).
3. Extraia o jogo da sua ISO: `python tools/extract_iso.py "caminho\do\jogo.iso"`
4. Compile: `build.cmd`

O executável fica em `out/build/win-amd64/Release/superman_returns.exe`.

## Estrutura

| Caminho | Conteúdo |
| --- | --- |
| `superman_returns_manifest.toml` | Configuração da recompilação |
| `rust/` | Camada própria do port, em Rust: padrões, perfil da GPU e correções |
| `src/` | Cola em C++ entre o SDK, o jogo recompilado e a camada Rust |
| `tools/` | Extrator da ISO e teste automatizado |
| `generated/`, `game/`, `.tools/`, `out/`, `logs/` | Só na sua máquina, ignorados pelo Git |

## Correções

### Cena 3D preta

O driver do ReXGlue cria os pipelines gráficos em segundo plano e, enquanto um pipeline não fica pronto, pula os desenhos que dependem dele. Quando isso acontece na entrada da cidade, a cena 3D fica preta até o jogo fechar, embora o HUD, os menus e as legendas apareçam. O port desliga esse modo (`gpu.xenos.async_shader_compilation=false`): cada pipeline é criado antes do desenho e vai para um cache, que é carregado na abertura do jogo a partir da segunda vez.

O executável também aceita caminhos longos (`res/superman_returns.manifest`). Sem isso o cache não abre quando o caminho passa de 260 caracteres.

### Crash na thread de áudio

O mixer do jogo (`sub_826592F0`) espera o decodificador XMA entregar as amostras de cada som sem limite de tempo. Quando um som fica sem dados de entrada, a espera não acaba, a fila de comandos de áudio de 1 MB deixa de ser esvaziada e o jogo escreve além do fim dela.

Um hook no fim desse laço (`src/superman_returns_hooks.cpp`, em `0x826595B8`) consulta `rust/src/mixer.rs`: depois de 10 ms sem amostras, o mixer segue sem aquele som e volta a usá-lo assim que ele tiver dados. As ocorrências aparecem no log com `--log.level=debug`.

### Threads em espera ativa

No console, cada thread do jogo tinha um núcleo só para ela, e por isso elas esperam perguntando sem parar se já está na hora do próximo quadro. No PC isso mantinha cinco núcleos a 100%. `rust/src/pacing.rs` faz a thread dormir cerca de 0,5 ms entre uma pergunta e outra, menos que um passo do relógio do jogo (1 ms).

Medido num i5-12450HX com RTX 3050 6GB Laptop. A tela de título mostra um voo em 3D pela cidade que não depende do jogador, e por isso serve de comparação:

| | Antes | Depois |
|---|---|---|
| CPU na tela de título | 5,70 núcleos | 0,76 núcleo |
| CPU durante o jogo | 5,65 núcleos | 1,06 núcleo |
| FPS médio / mínimo na tela de título | 29,93 / 27,96 | 30,00 / 29,94 |
| Pior quadro na tela de título | 72,3 ms | 42,2 ms |

Os testes da camada Rust rodam com `cargo test` dentro de `rust/`.
