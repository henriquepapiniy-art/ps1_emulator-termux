# PS1 Emulator Rust para Termux

**Versão:** 0.1.0  
**Alvo inicial:** Android/Termux ARM64 (AArch64)  
**Linguagem:** Rust (sem dependências externas)

## Estado do projeto

A versão 0.1 estabelece a estrutura do projeto, diagnóstico do ambiente e estado inicial para a futura CPU MIPS R3000A. **Não existe emulação funcional de jogos nesta versão.** Não há ainda CPU executora, GPU, áudio, BIOS, leitura de discos ou compatibilidade com imagens de jogos.

## Estrutura

```text
.
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── diagnostics.rs
│   └── cpu/
│       └── mod.rs
├── scripts/
│   └── setup-termux.sh
└── .github/
    └── workflows/
        └── rust.yml
```

## Requisitos

- Android com Termux instalado.
- Dispositivo ARM64/AArch64 é o alvo principal.
- Conexão com a internet para instalar os pacotes.
- Pacotes Termux: `rust`, `git`, `clang` e `make`.

## Instalação no Termux

Clone o repositório e entre na pasta:

```bash
git clone https://github.com/henriquepapiniy-art/ps1_emulator-termux.git
cd ps1_emulator-termux
```

Execute o script de preparação:

```bash
bash scripts/setup-termux.sh
```

O script atualiza os pacotes, instala Rust/Cargo e ferramentas de compilação, e informa a arquitetura detectada.

## Compilar e testar

Na raiz do projeto:

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Para executar o diagnóstico:

```bash
cargo run --release
```

O relatório mostra sistema operacional, arquitetura Rust e largura de ponteiro. A indicação ARM64 é uma verificação inicial; a confirmação real deve ser feita compilando e executando no dispositivo Termux.

## Preparação da CPU MIPS R3000A (versão 0.2)

O módulo `src/cpu/` reserva:
- 32 registradores gerais de 32 bits;
- Program Counter (PC), inicializado no endereço de boot `0xBFC00000`;
- registradores HI e LO.

A versão 0.2 poderá adicionar, em etapas testáveis, decodificação de instruções MIPS I, operações aritméticas/lógicas, desvios, exceções e acesso à memória. O registrador zero (`r0`) deverá permanecer constante em zero durante a execução.

## Limitações conhecidas da versão 0.1

- Estrutura experimental, sem núcleo de emulação.
- Sem BIOS, SPU, GPU, CD-ROM ou controle.
- Nenhum jogo pode ser iniciado nesta versão.
- O CI do GitHub Actions executa formatação, testes, Clippy e build em runner Linux x86_64; isso não substitui um teste nativo no Termux ARM64.

## Licença

MIT.
