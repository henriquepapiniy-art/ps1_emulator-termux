mod cpu;
mod diagnostics;

use cpu::{memory::TestMemory, CpuState};
use std::process::ExitCode;

fn main() -> ExitCode {
    println!("PS1 Emulator Rust v{}", env!("CARGO_PKG_VERSION"));
    println!("Núcleo inicial MIPS R3000A — subconjunto MIPS I.\n");
    diagnostics::print_report();

    let cpu = CpuState::default();
    println!("\nCPU MIPS: PC = {:#010X}, 32 registradores, HI = {}, LO = {}.", cpu.pc, cpu.hi, cpu.lo);
    println!("Registrador zero (r0): {}", cpu.registers[0]);

    // Demonstração limitada: ADDIU r1, r0, 1 em memória isolada.
    let mut memory = TestMemory::new(cpu.pc, 4);
    if memory.load_words(cpu.pc, &[0x2401_0001]).is_ok() {
        let mut demo = cpu;
        if demo.step(&mut memory).is_ok() {
            println!("Teste de execução: ADDIU r1, r0, 1 -> r1 = {}", demo.registers[1]);
        }
    }
    println!("Sem BIOS, GPU, SPU, CD-ROM ou execução de jogos nesta versão.");
    ExitCode::SUCCESS
}
