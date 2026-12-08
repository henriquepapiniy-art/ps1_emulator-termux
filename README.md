# PS1 Emulator Rust para Termux

**Versão:** 0.2.0  
**Alvo inicial:** Android/Termux ARM64 (AArch64)  
**Linguagem:** Rust, sem dependências externas.

## Estado da versão 0.2

Implementa um núcleo inicial executável da CPU MIPS R3000A: 32 registradores gerais, PC, HI/LO, busca e execução de um subconjunto MIPS I. LW/SW usam memória plana isolada para testes.

**Ainda não é um emulador completo de PlayStation 1.** Não há BIOS, mapa real de memória, GPU, SPU, CD-ROM, DMA, timers, controladores ou suporte para iniciar jogos.

## Instruções implementadas

| Grupo | Instruções | Comportamento |
|---|---|---|
| Aritmética R | ADD, ADDU, SUB, SUBU | ADD/SUB detectam overflow signed; ADDU/SUBU fazem wrap de 32 bits |
| Lógica R | AND, OR, XOR, NOR | Operações bit a bit |
| Comparação R | SLT, SLTU | Comparação signed e unsigned |
| Imediatas | ADDI, ADDIU | Imediata com extensão de sinal; ADDI detecta overflow |
| Lógica imediata | ANDI, ORI, XORI | Imediata com extensão de zero |
| Constante | LUI | Imediata nos 16 bits superiores |
| Memória | LW, SW | Palavras alinhadas de 32 bits via trait Memory |
| Desvios | BEQ, BNE | Offset relativo com sinal e delay slot |
| Saltos | J, JAL | Alvo pseudo-direto; JAL grava r31 = PC + 8 |

r0 permanece sempre zero. Registradores gerais, PC, HI e LO têm 32 bits. O delay slot de uma instrução é preservado para branches e jumps. Endereços LW/SW devem ser alinhados em quatro bytes.

ADD, SUB e ADDI retornam ArithmeticOverflow e não gravam o destino quando ocorre overflow signed. Instruções não implementadas retornam ReservedInstruction. O mecanismo completo de exceções do processador ainda não está modelado.

## Estrutura

```text
src/
├── main.rs
├── diagnostics.rs
└── cpu/
    ├── mod.rs
    └── memory.rs
```

## Instalação no Termux

```bash
git clone https://github.com/henriquepapiniy-art/ps1_emulator-termux.git
cd ps1_emulator-termux
bash scripts/setup-termux.sh
```

Para atualizar uma cópia existente: `git pull origin main`.

## Compilar, testar e executar

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run --release
```

O GitHub Actions executa os mesmos quatro comandos em runner Linux. Isso não substitui teste nativo no Termux ARM64.

## Preparação da memória para a versão 0.3

A CPU usa o trait `cpu::memory::Memory`, com leitura e escrita de palavras de 32 bits. `TestMemory` é uma RAM plana para testes. Na versão 0.3, outra implementação poderá mapear RAM principal, BIOS e registradores de hardware do PS1 sem acoplar esses dispositivos à CPU.

## Diagnósticos preservados da versão 0.1

O módulo diagnostics continua informando sistema operacional, arquitetura e largura de ponteiro, além de verificar se o alvo é candidato a Termux ARM64. A confirmação final depende de compilar e executar no próprio aparelho.

## Limitações técnicas

- Subconjunto explícito de MIPS I; instruções não listadas não são executadas.
- Sem pipeline, cache, TLB, coprocessadores, exceções completas ou interrupções.
- HI/LO existem como estado, mas MULT/DIV e transferências HI/LO não estão implementadas.
- LW/SW suportam palavras alinhadas de 32 bits; não há byte/halfword ou exceções detalhadas.
- Memória atual é de teste, não o mapa de memória do console.
- Nenhum jogo pode ser iniciado nesta versão.

## Licença

MIT.
