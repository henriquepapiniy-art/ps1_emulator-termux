mod cpu;
mod diagnostics;

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("PS1 Emulator Rust v{}", env!("CARGO_PKG_VERSION"));
    println!("Base de desenvolvimento — nenhuma emulação de jogos nesta versão.\n");

    diagnostics::print_report();

    let cpu = cpu::CpuState::default();
    println!(
        "\nPreparação MIPS R3000A: PC = {:#010X}, 32 registradores, HI = {}, LO = {}.",
        cpu.pc, cpu.hi, cpu.lo
    );
    println!("Registrador zero (r0): {}", cpu.registers[0]);
    println!("Próxima etapa: implementar decodificação e execução de instruções na versão 0.2.");

    ExitCode::SUCCESS
}
