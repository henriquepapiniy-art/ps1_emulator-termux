# PS1 Emulator Rust para Termux e Android

**Versão:** 0.4.0  
**Alvos:** Termux ARM64 e Android ARM64 (arm64-v8a)

## Estado do projeto

Este repositório contém um **protótipo de emulador**, não um emulador de jogos completo. O núcleo Rust inclui um subconjunto inicial da CPU MIPS R3000A e mapa inicial de memória PS1 (RAM, espelhos, Scratchpad e região BIOS externa). A camada Android carrega o núcleo Rust como biblioteca nativa por JNI e mostra seu estado.

Ainda não há GPU/GTE, SPU, CD-ROM, DMA, timers, controladores, interrupções completas ou fluxo de boot de jogo. Portanto, o APK não executa jogos e não deve ser divulgado como emulador funcional.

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

O workflow `Android APK ARM64` compila a biblioteca nativa, gera o APK Debug, verifica a presença da biblioteca ARM64 e publica o artefato `ps1-emulator-prototype-arm64-debug` por 14 dias. Abra Actions, selecione a execução concluída e baixe o artefato na seção Artifacts.

## Núcleo Rust e Termux

A separação em biblioteca mantém o mesmo núcleo disponível para o binário Termux e para Android. Os módulos de CPU, memória e diagnósticos permanecem em `src/`.

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

O workflow Rust CI continua ativo. A compilação Android no GitHub Actions não equivale a teste no dispositivo físico; o APK deve ser instalado e validado em um Android ARM64.

## BIOS

Nenhuma BIOS proprietária é distribuída. O núcleo aceita uma imagem externa de exatamente 512 KiB através de `Ps1Memory::load_bios`. O usuário deve fornecer uma cópia obtida legalmente.

## Próximas etapas técnicas

Completar progressivamente os dispositivos e o barramento do PS1, começando por registradores de hardware, interrupções e timers; depois DMA, GPU/GTE, SPU e CD-ROM, com testes por componente antes de implementar execução de jogos.
