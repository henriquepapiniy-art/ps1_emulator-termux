//! Núcleo inicial da CPU MIPS R3000A: subconjunto executável de MIPS I.
pub mod memory;

use memory::Memory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuError {
    ArithmeticOverflow,
    AddressError(u32),
    ReservedInstruction(u32),
}

/// Estado arquitetural de 32 bits. next_pc mantém o delay slot do MIPS.
#[derive(Debug, Clone)]
pub struct CpuState {
    pub registers: [u32; 32],
    pub pc: u32,
    pub hi: u32,
    pub lo: u32,
    next_pc: u32,
}

impl Default for CpuState {
    fn default() -> Self { Self::new(0xBFC0_0000) }
}

impl CpuState {
    pub fn new(pc: u32) -> Self {
        Self { registers: [0; 32], pc, hi: 0, lo: 0, next_pc: pc.wrapping_add(4) }
    }

    pub fn reg(&self, index: usize) -> u32 { self.registers[index] }

    pub fn set_reg(&mut self, index: usize, value: u32) {
        if index > 0 && index < 32 { self.registers[index] = value; }
        self.registers[0] = 0;
    }

    /// Busca, avança o PC e executa uma instrução, retornando seu endereço.
    pub fn step<M: Memory>(&mut self, memory: &mut M) -> Result<u32, CpuError> {
        let address = self.pc;
        let instruction = memory.read_word(address)?;
        self.pc = self.next_pc;
        self.next_pc = self.next_pc.wrapping_add(4);
        self.execute(instruction, address, memory)?;
        self.registers[0] = 0;
        Ok(address)
    }

    fn execute<M: Memory>(&mut self, ins: u32, address: u32, memory: &mut M) -> Result<(), CpuError> {
        let op = ins >> 26;
        let rs = ((ins >> 21) & 31) as usize;
        let rt = ((ins >> 16) & 31) as usize;
        let rd = ((ins >> 11) & 31) as usize;
        let imm = ins as u16;
        let simm = (imm as i16 as i32) as u32;
        let a = self.registers[rs];
        let b = self.registers[rt];

        match op {
            0x00 => {
                let value = match ins & 0x3f {
                    0x20 => (a as i32).checked_add(b as i32).ok_or(CpuError::ArithmeticOverflow)? as u32,
                    0x21 => a.wrapping_add(b),
                    0x22 => (a as i32).checked_sub(b as i32).ok_or(CpuError::ArithmeticOverflow)? as u32,
                    0x23 => a.wrapping_sub(b),
                    0x24 => a & b,
                    0x25 => a | b,
                    0x26 => a ^ b,
                    0x27 => !(a | b),
                    0x2a => ((a as i32) < (b as i32)) as u32,
                    0x2b => (a < b) as u32,
                    _ => return Err(CpuError::ReservedInstruction(ins)),
                };
                self.set_reg(rd, value);
            }
            0x08 => {
                let value = (a as i32).checked_add(simm as i32).ok_or(CpuError::ArithmeticOverflow)?;
                self.set_reg(rt, value as u32);
            }
            0x09 => self.set_reg(rt, a.wrapping_add(simm)),
            0x0c => self.set_reg(rt, a & imm as u32),
            0x0d => self.set_reg(rt, a | imm as u32),
            0x0e => self.set_reg(rt, a ^ imm as u32),
            0x0f => self.set_reg(rt, (imm as u32) << 16),
            0x23 => {
                let value = memory.read_word(a.wrapping_add(simm))?;
                self.set_reg(rt, value);
            }
            0x2b => memory.write_word(a.wrapping_add(simm), b)?,
            0x04 | 0x05 => {
                let taken = if op == 0x04 { a == b } else { a != b };
                if taken {
                    self.next_pc = address.wrapping_add(4).wrapping_add(((imm as i16 as i32) << 2) as u32);
                }
            }
            0x02 | 0x03 => {
                if op == 0x03 { self.set_reg(31, address.wrapping_add(8)); }
                self.next_pc = ((address.wrapping_add(4)) & 0xf000_0000) | ((ins & 0x03ff_ffff) << 2);
            }
            _ => return Err(CpuError::ReservedInstruction(ins)),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use memory::TestMemory;
    const BASE: u32 = 0x1000;
    fn r(rs: u8, rt: u8, rd: u8, funct: u8) -> u32 {
        ((rs as u32) << 21) | ((rt as u32) << 16) | ((rd as u32) << 11) | funct as u32
    }
    fn i(op: u8, rs: u8, rt: u8, imm: u16) -> u32 {
        ((op as u32) << 26) | ((rs as u32) << 21) | ((rt as u32) << 16) | imm as u32
    }
    fn execute(cpu: &mut CpuState, words: &[u32]) {
        let mut mem = TestMemory::new(BASE, 256);
        mem.load_words(BASE, words).unwrap();
        for _ in 0..words.len() { cpu.step(&mut mem).unwrap(); }
    }

    #[test]
    fn initializes_register_file_pc_hi_lo_and_zero() {
        let mut cpu = CpuState::new(BASE);
        cpu.set_reg(0, 9);
        assert_eq!(cpu.registers.len(), 32);
        assert_eq!(cpu.reg(0), 0);
        assert_eq!((cpu.pc, cpu.hi, cpu.lo), (BASE, 0, 0));
    }

    #[test]
    fn arithmetic_add_addu_sub_subu_and_signed_overflow() {
        let mut cpu = CpuState::new(BASE);
        cpu.set_reg(1, 7); cpu.set_reg(2, 5);
        execute(&mut cpu, &[r(1,2,3,0x20), r(1,2,4,0x21), r(1,2,5,0x22), r(1,2,6,0x23)]);
        assert_eq!([cpu.reg(3),cpu.reg(4),cpu.reg(5),cpu.reg(6)], [12,12,2,2]);
        let mut cpu = CpuState::new(BASE);
        cpu.set_reg(1, i32::MAX as u32); cpu.set_reg(2, 1);
        let mut mem = TestMemory::new(BASE, 8); mem.load_words(BASE, &[r(1,2,3,0x20)]).unwrap();
        assert_eq!(cpu.step(&mut mem), Err(CpuError::ArithmeticOverflow));
    }

    #[test]
    fn logical_and_comparison_instruction_groups() {
        let mut cpu = CpuState::new(BASE);
        cpu.set_reg(1, 0xffff_0000); cpu.set_reg(2, 0x0f0f_0f0f);
        execute(&mut cpu, &[r(1,2,3,0x24),r(1,2,4,0x25),r(1,2,5,0x26),r(1,2,6,0x27)]);
        assert_eq!([cpu.reg(3),cpu.reg(4),cpu.reg(5),cpu.reg(6)], [0x0f0f_0000,0xffff_0f0f,0xf0f0_0f0f,0x0000_f0f0]);
        let mut cmp = CpuState::new(BASE);
        cmp.set_reg(1, u32::MAX); cmp.set_reg(2, 1);
        execute(&mut cmp, &[r(1,2,3,0x2a),r(1,2,4,0x2b)]);
        assert_eq!([cmp.reg(3),cmp.reg(4)], [1,0]);
    }

    #[test]
    fn immediate_instruction_group_and_addi_overflow() {
        let mut cpu = CpuState::new(BASE); cpu.set_reg(1, 10);
        execute(&mut cpu, &[i(0x09,1,2,5),i(0x0c,2,3,7),i(0x0d,2,4,0x10),i(0x0e,2,5,3),i(0x0f,0,6,0x1234)]);
        assert_eq!([cpu.reg(2),cpu.reg(3),cpu.reg(4),cpu.reg(5),cpu.reg(6)], [15,7,31,12,0x1234_0000]);
        let mut over = CpuState::new(BASE); over.set_reg(1, i32::MAX as u32);
        let mut mem = TestMemory::new(BASE, 8); mem.load_words(BASE, &[i(0x08,1,2,1)]).unwrap();
        assert_eq!(over.step(&mut mem), Err(CpuError::ArithmeticOverflow));
    }

    #[test]
    fn lw_and_sw_use_injected_test_memory() {
        let mut cpu = CpuState::new(BASE); cpu.set_reg(1, BASE + 64); cpu.set_reg(2, 0xCAFE_BABE);
        let mut mem = TestMemory::new(BASE, 128);
        mem.load_words(BASE, &[i(0x2b,1,2,0),i(0x23,1,3,0)]).unwrap();
        cpu.step(&mut mem).unwrap(); cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.reg(3), 0xCAFE_BABE);
    }

    #[test]
    fn beq_and_bne_apply_delay_slot() {
        let mut cpu = CpuState::new(BASE); cpu.set_reg(1, 4); cpu.set_reg(2, 4);
        let mut mem = TestMemory::new(BASE, 64);
        mem.load_words(BASE, &[i(0x04,1,2,2),i(0x09,0,3,7),i(0x09,0,4,1),i(0x05,1,0,1),i(0x09,0,5,5),i(0x09,0,6,6)]).unwrap();
        cpu.step(&mut mem).unwrap(); assert_eq!(cpu.pc, BASE + 4);
        cpu.step(&mut mem).unwrap(); assert_eq!(cpu.reg(3), 7);
        cpu.step(&mut mem).unwrap(); assert_eq!(cpu.reg(4), 0);
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.pc, BASE + 20);
        assert_eq!(cpu.reg(5), 5);
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.reg(6), 6);
    }

    #[test]
    fn jump_and_jal_preserve_delay_slot_and_link_address() {
        let target = BASE + 0x20;
        let j = (0x02u32 << 26) | ((target >> 2) & 0x03ff_ffff);
        let mut cpu = CpuState::new(BASE);
        let mut mem = TestMemory::new(BASE, 64);
        mem.load_words(BASE, &[j,i(0x09,0,1,1)]).unwrap();
        cpu.step(&mut mem).unwrap(); assert_eq!(cpu.pc, BASE + 4);
        cpu.step(&mut mem).unwrap(); assert_eq!(cpu.pc, target);
        let jal = (0x03u32 << 26) | ((target >> 2) & 0x03ff_ffff);
        let mut link = CpuState::new(BASE);
        let mut mem2 = TestMemory::new(BASE, 64);
        mem2.load_words(BASE, &[jal,i(0x09,0,2,2)]).unwrap();
        link.step(&mut mem2).unwrap(); assert_eq!(link.reg(31), BASE + 8);
        link.step(&mut mem2).unwrap(); assert_eq!(link.pc, target);
    }
}
