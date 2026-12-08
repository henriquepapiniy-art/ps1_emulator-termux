//! Estruturas iniciais para a futura CPU MIPS R3000A.
//!
//! A versão 0.1 apenas reserva o estado arquitetural. Não há decodificador,
//! pipeline, execução de instruções, exceções ou integração com memória.

/// Estado mínimo de registradores para organizar a implementação da CPU.
#[derive(Debug, Clone)]
pub struct CpuState {
    /// Registradores gerais MIPS: r0..r31. O r0 permanece sempre zero
    /// quando a lógica de execução for implementada.
    pub registers: [u32; 32],
    /// Program Counter de 32 bits.
    pub pc: u32,
    /// Registrador HI da multiplicação/divisão MIPS.
    pub hi: u32,
    /// Registrador LO da multiplicação/divisão MIPS.
    pub lo: u32,
}

impl Default for CpuState {
    fn default() -> Self {
        Self {
            registers: [0; 32],
            pc: 0xBFC0_0000,
            hi: 0,
            lo: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_register_file_and_boot_pc() {
        let cpu = CpuState::default();
        assert_eq!(cpu.registers.len(), 32);
        assert!(cpu.registers.iter().all(|value| *value == 0));
        assert_eq!(cpu.pc, 0xBFC0_0000);
        assert_eq!(cpu.hi, 0);
        assert_eq!(cpu.lo, 0);
    }
}
