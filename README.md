# PS1 Emulator Rust para Termux e Android

**Versão:** 0.4.0  
**Alvos:** Termux ARM64 e Android ARM64 (arm64-v8a)

## Estado do projeto

Este repositório contém um **protótipo de emulador**, não um emulador de jogos completo. O núcleo Rust inclui um subconjunto inicial da CPU MIPS R3000A e mapa inicial de memória PS1 (RAM, espelhos, Scratchpad e região BIOS externa). A camada Android carrega o núcleo Rust como biblioteca nativa por JNI e mostra seu estado.

Ainda não há GPU/GTE, SPU, CD-ROM, DMA, timers, controladores, interrupções completas ou fluxo de boot de jogo. Portanto, o APK não executa jogos e não deve ser divulgado como emulador funcional.

## Desempenho e metas de atualização

As metas de 60 quadros por segundo e compatibilidade com telas de 120 Hz ainda não foram demonstradas. O projeto não possui renderer, sincronização de vídeo ou pipeline de quadros completo; por isso, nenhum número de FPS é publicado.

O acesso alinhado de 16 e 32 bits em `Ps1Memory` agora resolve a região uma vez e lê/escreve diretamente na fatia correspondente, em vez de decompor cada palavra em várias chamadas de `read8`/`write8`. Os métodos genéricos de `Memory` continuam disponíveis para outras implementações. Testes cobrem alinhamento, RAM espelhada, Scratchpad e limites das regiões.

### Benchmark reproduzível

O benchmark `benches/core_perf.rs` mede:
- throughput do interpretador com um loop MIPS determinístico (instruções por segundo);
- pares de escrita/leitura alinhadas na RAM PS1.

Execute em uma máquina alvo, de preferência no próprio Android ARM64/Termux, para obter dados representativos:

```bash
cargo bench --bench core_perf
```

Os resultados dependem do processador, compilador, perfil térmico e configuração de energia. Os números do runner GitHub Actions são apenas referência de CI, não uma previsão de FPS no telefone. Não existe benchmark de renderização enquanto a GPU não estiver implementada.

## Android

O projeto Android fica em `app/`, usa Gradle Kotlin DSL, Java 17, Android SDK 35, minSdk 23 e ABI exclusiva `arm64-v8a`. O código Rust é compilado como `libps1_emulator.so` (crate types `rlib` e `cdylib`) e chamado pela Activity através de JNI.

### Gerar APK Debug localmente

Requisitos: Rust stable, target `aarch64-linux-android`, Android SDK/NDK, Java 17, Gradle e cargo-ndk.

```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release --lib
gradle :app:assembleDebug
```

APK: `app/build/outputs/apk/debug/app-debug.apk`.

### GitHub Actions

O workflow `Android APK ARM64` formata e testa o núcleo, executa Clippy e o benchmark de CPU/memória, compila a biblioteca nativa, gera o APK Debug, verifica a presença da biblioteca ARM64 e publica o artefato `ps1-emulator-prototype-arm64-debug` por 14 dias. Abra Actions, selecione a execução concluída e baixe o artefato na seção Artifacts.

## Núcleo Rust e Termux

A separação em biblioteca mantém o mesmo núcleo disponível para o binário Termux e para Android. Os módulos de CPU, memória e diagnósticos permanecem em `src/`.

```bash
cargo fmt --all
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo bench --bench core_perf
cargo build --release
cargo run --release
```

A compilação Android no GitHub Actions não equivale a teste no dispositivo físico; o APK deve ser instalado e validado em um Android ARM64.

## BIOS

Nenhuma BIOS proprietária é distribuída. O núcleo aceita uma imagem externa de exatamente 512 KiB através de `Ps1Memory::load_bios`. O usuário deve fornecer uma cópia obtida legalmente.

## Próximas etapas técnicas

1. Completar o conjunto de instruções MIPS I, exceções, load-delay e temporização de ciclos, com testes de conformidade antes de micro-otimizações adicionais.
2. Implementar registradores de hardware, interrupções e timers; depois DMA, GPU/GTE, SPU e CD-ROM.
3. Escolher renderer Android após existir uma GPU funcional: OpenGL ES é a opção inicial de compatibilidade; Vulkan só deve ser adotado após benchmark comparativo e fallback.
4. Definir sincronização de CPU/GPU/áudio com base nos ciclos de hardware. Evitar threads independentes sem modelo de sincronização, pois isso pode quebrar a temporização do PS1.
5. Implementar frame pacing com relógio monotônico e apresentação sincronizada ao display. Em tela de 120 Hz, apresentar cada quadro em dois intervalos de refresh para manter a cadência de 60 Hz do jogo, sem duplicar a velocidade da emulação.
6. Medir CPU, memória, renderização, latência e estabilidade térmica em dispositivos ARM64 reais. NEON só deve ser usado em rotinas vetorizáveis comprovadas por perfil.
