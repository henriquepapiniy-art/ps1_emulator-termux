mod cpu;
mod diagnostics;

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("PS1 Emulator Rust v{}", env!("CARGO_PKG_VERSION"));
    println!("Base de desenvolvimento — nenhuma emulação de jogos nesta versão.\n");

    diagnostics::print_report();

    let cpu = cpu::CpuState::default();
    println!(
        "\nPreparação MIPS R3000A: estado inicial criado (PC = {:#010X}).",
        cpu.pc
    );
    println!("Próxima etapa: implementar decodificação e execução de instruções na versão 0.2.");

    ExitCode::SUCCESS
}
