use ps1_emulator::cpu::{memory::{Memory, Ps1Memory}, CpuState};
use std::process::ExitCode;

fn main() -> ExitCode {
    println!("{}", ps1_emulator::core_status());
    ps1_emulator::diagnostics::print_report();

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
