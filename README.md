# PS1 Emulator Rust para Termux

**Versão:** 0.3.0  
**Alvo inicial:** Android/Termux ARM64 (AArch64)  
**Linguagem:** Rust, sem dependências externas.

## Estado da versão 0.3

A versão 0.3 adiciona o mapa inicial de memória do PlayStation 1 e mantém o núcleo MIPS R3000A e as instruções MIPS I da versão 0.2. A CPU continua genérica sobre o trait Memory; Ps1Memory fornece a implementação do console, enquanto TestMemory permanece disponível para testes da CPU.

**Não é um emulador completo.** Ainda não existem GPU, SPU, CD-ROM, DMA, timers, controladores, interrupções ou execução de jogos.

## Mapa de memória implementado

| Região | Endereços físicos | Tamanho | Acesso |
|---|---:|---:|---|
| RAM principal | 0x00000000–0x001FFFFF | 2 MiB | Leitura/escrita |
| Espelhos da RAM | 0x00200000–0x007FFFFF | janela de 8 MiB total | Alias para os mesmos 2 MiB |
| Scratchpad | 0x1F800000–0x1F8003FF | 1 KiB | Leitura/escrita |
| BIOS | 0x1FC00000–0x1FC7FFFF | 512 KiB | Somente leitura, requer imagem externa |

A RAM também é acessível pelos segmentos KSEG0 (0x80000000–0x807FFFFF) e KSEG1 (0xA0000000–0xA07FFFFF), que são convertidos para o endereço físico correspondente. Os endereços não mapeados retornam AddressError.

A janela de RAM de 8 MiB repete a mesma RAM física de 2 MiB. Scratchpad e BIOS não são aliases da RAM.

## Acesso e erros

A interface Memory oferece read8, read16, read_word (32 bits), write8, write16 e write_word (32 bits), em little-endian. Acessos de 16 bits exigem alinhamento de 2 bytes; acessos de 32 bits exigem alinhamento de 4 bytes. Acessos inválidos retornam AddressError, escrita na BIOS retorna ReadOnlyAddress e leitura da BIOS antes de carregar uma imagem retorna BiosNotLoaded.

Ps1Memory::load_bios aceita uma imagem externa de exatamente 512 KiB. Nenhum arquivo de BIOS é incluído ou baixado pelo projeto. O usuário deve possuir e fornecer legalmente sua própria imagem. A região reservada não é preenchida com instruções fictícias.

## CPU MIPS R3000A

Mantidas as instruções da versão 0.2: ADD, ADDU, SUB, SUBU, AND, OR, XOR, NOR, SLT, SLTU, ADDI, ADDIU, ANDI, ORI, XORI, LUI, LW, SW, BEQ, BNE, J e JAL. ADD/SUB/ADDI detectam overflow signed; as operações unsigned fazem wrap de 32 bits. O banco tem 32 registradores de 32 bits, r0 é fixo em zero, e PC/HI/LO têm 32 bits.

LW e SW continuam acessando palavras alinhadas via Memory; agora podem operar sobre Ps1Memory. Acesso de byte e meia palavra está disponível pela interface de memória, mas as instruções LB/LH/SB/SH ainda não foram implementadas na CPU.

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

O GitHub Actions executa as verificações em runner Linux. Isso não substitui teste nativo no Termux ARM64.

## Diagnósticos preservados

O módulo diagnostics continua informando sistema operacional, arquitetura e largura de ponteiro e verifica se o alvo é candidato a Termux ARM64.

## Limitações

- Sem TLB, pipeline, cache, coprocessadores ou modelo completo de exceções/interrupções.
- Sem mapa de registradores de hardware, DMA ou temporizadores.
- BIOS somente pode ser lida depois de fornecida uma imagem externa de 512 KiB.
- A memória ainda não implementa todas as regiões e regras de barramento do console.
- Nenhum jogo pode ser iniciado nesta versão.

## Próxima etapa

A versão 0.4 poderá adicionar as demais regiões de hardware e integração progressiva dos dispositivos, mantendo a separação entre CPU, barramento e periféricos.

## Licença

MIT.
