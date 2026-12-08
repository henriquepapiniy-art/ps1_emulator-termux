pub mod cpu;
mod diagnostics;

use cpu::{memory::{Memory, Ps1Memory}, CpuState};
use std::process::ExitCode;

fn main() -> ExitCode {
    println!("PS1 Emulator Rust v{}", env!("CARGO_PKG_VERSION"));
    println!("Núcleo MIPS R3000A com mapa inicial de memória PS1.\n");
    diagnostics::print_report();

    let mut memory = Ps1Memory::new();
    let cpu = CpuState::default();
    println!("CPU MIPS: PC = {:#010X}, 32 registradores, HI = {}, LO = {}.", cpu.pc, cpu.hi, cpu.lo);
    println!("RAM: 2 MiB; Scratchpad: 1 KiB; região BIOS: 512 KiB reservados.");
    println!("BIOS carregada: {}. Nenhuma BIOS proprietária é distribuída.", memory.bios_loaded());
    match memory.read_word(cpu.pc) {
        Ok(word) => println!("Primeira palavra no vetor de reset: {word:#010X}"),
        Err(error) => println!("Leitura do vetor de reset indisponível: {error:?}"),
    }
    println!("A CPU pode usar Ps1Memory; BIOS externa é necessária para ler a região de boot.");
    ExitCode::SUCCESS
}
