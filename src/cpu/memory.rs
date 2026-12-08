//! Mapa de memória PS1 com RAM, Scratchpad e região de BIOS externa.
use super::CpuError;

pub const RAM_SIZE: usize = 2 * 1024 * 1024;
pub const SCRATCHPAD_SIZE: usize = 1024;
pub const BIOS_SIZE: usize = 512 * 1024;
pub const RAM_PHYSICAL_BASE: u32 = 0x0000_0000;
pub const SCRATCHPAD_BASE: u32 = 0x1F80_0000;
pub const BIOS_BASE: u32 = 0x1FC0_0000;
const RAM_MIRROR_WINDOW: u32 = 8 * 1024 * 1024;

pub trait Memory {
    fn read8(&mut self, address: u32) -> Result<u8, CpuError>;
    fn write8(&mut self, address: u32, value: u8) -> Result<(), CpuError>;

    fn read16(&mut self, address: u32) -> Result<u16, CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        let lo = self.read8(address)? as u16;
        let hi = self.read8(address.wrapping_add(1))? as u16;
        Ok(lo | (hi << 8))
    }

    fn read_word(&mut self, address: u32) -> Result<u32, CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        let lo = self.read16(address)? as u32;
        let hi = self.read16(address.wrapping_add(2))? as u32;
        Ok(lo | (hi << 16))
    }

    fn write16(&mut self, address: u32, value: u16) -> Result<(), CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        self.write8(address, value as u8)?;
        self.write8(address.wrapping_add(1), (value >> 8) as u8)
    }

    fn write_word(&mut self, address: u32, value: u32) -> Result<(), CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        self.write16(address, value as u16)?;
        self.write16(address.wrapping_add(2), (value >> 16) as u16)
    }
}

/// RAM de teste da versão 0.2, mantida para preservar os testes existentes.
#[derive(Debug, Clone)]
pub struct TestMemory { base: u32, bytes: Vec<u8> }

impl TestMemory {
    pub fn new(base: u32, size: usize) -> Self { Self { base, bytes: vec![0; size] } }
    fn offset(&self, address: u32, width: usize) -> Result<usize, CpuError> {
        let offset = address.checked_sub(self.base).ok_or(CpuError::AddressError(address))? as usize;
        if offset.checked_add(width).is_none_or(|end| end > self.bytes.len()) {
            return Err(CpuError::AddressError(address));
        }
        Ok(offset)
    }
    pub fn load_words(&mut self, address: u32, words: &[u32]) -> Result<(), CpuError> {
        for (index, word) in words.iter().enumerate() {
            self.write_word(address.wrapping_add((index as u32).wrapping_mul(4)), *word)?;
        }
        Ok(())
    }
}

impl Memory for TestMemory {
    fn read8(&mut self, address: u32) -> Result<u8, CpuError> {
        let i = self.offset(address, 1)?; Ok(self.bytes[i])
    }
    fn write8(&mut self, address: u32, value: u8) -> Result<(), CpuError> {
        let i = self.offset(address, 1)?; self.bytes[i] = value; Ok(())
    }
    fn read16(&mut self, address: u32) -> Result<u16, CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        let i = self.offset(address, 2)?;
        Ok(u16::from_le_bytes(self.bytes[i..i + 2].try_into().expect("two bytes")))
    }
    fn read_word(&mut self, address: u32) -> Result<u32, CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        let i = self.offset(address, 4)?;
        Ok(u32::from_le_bytes(self.bytes[i..i + 4].try_into().expect("four bytes")))
    }
    fn write16(&mut self, address: u32, value: u16) -> Result<(), CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        let i = self.offset(address, 2)?;
        self.bytes[i..i + 2].copy_from_slice(&value.to_le_bytes()); Ok(())
    }
    fn write_word(&mut self, address: u32, value: u32) -> Result<(), CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        let i = self.offset(address, 4)?;
        self.bytes[i..i + 4].copy_from_slice(&value.to_le_bytes()); Ok(())
    }
}

/// Implementação de memória do PS1. A BIOS nunca é embutida no projeto.
#[derive(Debug, Clone)]
pub struct Ps1Memory {
    ram: Vec<u8>,
    scratchpad: Vec<u8>,
    bios: Vec<u8>,
    bios_loaded: bool,
}

impl Default for Ps1Memory {
    fn default() -> Self {
        Self {
            ram: vec![0; RAM_SIZE],
            scratchpad: vec![0; SCRATCHPAD_SIZE],
            bios: vec![0; BIOS_SIZE],
            bios_loaded: false,
        }
    }
}

impl Ps1Memory {
    pub fn new() -> Self { Self::default() }

    /// Carrega uma imagem de BIOS fornecida pelo usuário, exatamente 512 KiB.
    pub fn load_bios(&mut self, image: &[u8]) -> Result<(), CpuError> {
        if image.len() != BIOS_SIZE { return Err(CpuError::InvalidBiosSize(image.len())); }
        self.bios.copy_from_slice(image);
        self.bios_loaded = true;
        Ok(())
    }

    pub fn bios_loaded(&self) -> bool { self.bios_loaded }

    fn physical_address(address: u32) -> u32 {
        match address {
            0x8000_0000..=0xBFFF_FFFF => address & 0x1FFF_FFFF,
            _ => address,
        }
    }

    fn locate(&self, address: u32, write: bool) -> Result<Region, CpuError> {
        let physical = Self::physical_address(address);
        if physical < RAM_MIRROR_WINDOW {
            return Ok(Region::Ram((physical as usize) % RAM_SIZE));
        }
        if (SCRATCHPAD_BASE..SCRATCHPAD_BASE + SCRATCHPAD_SIZE as u32).contains(&physical) {
            return Ok(Region::Scratchpad((physical - SCRATCHPAD_BASE) as usize));
        }
        if (BIOS_BASE..BIOS_BASE + BIOS_SIZE as u32).contains(&physical) {
            if write { return Err(CpuError::ReadOnlyAddress(address)); }
            if !self.bios_loaded { return Err(CpuError::BiosNotLoaded); }
            return Ok(Region::Bios((physical - BIOS_BASE) as usize));
        }
        Err(CpuError::AddressError(address))
    }
}

enum Region { Ram(usize), Scratchpad(usize), Bios(usize) }

impl Memory for Ps1Memory {
    fn read8(&mut self, address: u32) -> Result<u8, CpuError> {
        match self.locate(address, false)? {
            Region::Ram(i) => Ok(self.ram[i]),
            Region::Scratchpad(i) => Ok(self.scratchpad[i]),
            Region::Bios(i) => Ok(self.bios[i]),
        }
    }

    fn write8(&mut self, address: u32, value: u8) -> Result<(), CpuError> {
        match self.locate(address, true)? {
            Region::Ram(i) => self.ram[i] = value,
            Region::Scratchpad(i) => self.scratchpad[i] = value,
            Region::Bios(_) => unreachable!("BIOS write rejected by locate"),
        }
        Ok(())
    }

    // Alinhamento garante que a operação inteira permanece dentro da região
    // física, inclusive no último word da RAM, Scratchpad ou BIOS.
    fn read16(&mut self, address: u32) -> Result<u16, CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        match self.locate(address, false)? {
            Region::Ram(i) => Ok(u16::from_le_bytes([self.ram[i], self.ram[i + 1]])),
            Region::Scratchpad(i) => Ok(u16::from_le_bytes([self.scratchpad[i], self.scratchpad[i + 1]])),
            Region::Bios(i) => Ok(u16::from_le_bytes([self.bios[i], self.bios[i + 1]])),
        }
    }

    fn read_word(&mut self, address: u32) -> Result<u32, CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        match self.locate(address, false)? {
            Region::Ram(i) => Ok(u32::from_le_bytes(self.ram[i..i + 4].try_into().expect("aligned RAM word"))),
            Region::Scratchpad(i) => Ok(u32::from_le_bytes(self.scratchpad[i..i + 4].try_into().expect("aligned scratchpad word"))),
            Region::Bios(i) => Ok(u32::from_le_bytes(self.bios[i..i + 4].try_into().expect("aligned BIOS word"))),
        }
    }

    fn write16(&mut self, address: u32, value: u16) -> Result<(), CpuError> {
        if address & 1 != 0 { return Err(CpuError::AddressError(address)); }
        let bytes = value.to_le_bytes();
        match self.locate(address, true)? {
            Region::Ram(i) => self.ram[i..i + 2].copy_from_slice(&bytes),
            Region::Scratchpad(i) => self.scratchpad[i..i + 2].copy_from_slice(&bytes),
            Region::Bios(_) => unreachable!("BIOS write rejected by locate"),
        }
        Ok(())
    }

    fn write_word(&mut self, address: u32, value: u32) -> Result<(), CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        let bytes = value.to_le_bytes();
        match self.locate(address, true)? {
            Region::Ram(i) => self.ram[i..i + 4].copy_from_slice(&bytes),
            Region::Scratchpad(i) => self.scratchpad[i..i + 4].copy_from_slice(&bytes),
            Region::Bios(_) => unreachable!("BIOS write rejected by locate"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_supports_8_16_and_32_bit_accesses() {
        let mut m = Ps1Memory::new();
        m.write8(0x10, 0xAB).unwrap();
        m.write16(0x20, 0xCDEF).unwrap();
        m.write_word(0x30, 0x1234_5678).unwrap();
        assert_eq!(m.read8(0x10).unwrap(), 0xAB);
        assert_eq!(m.read16(0x20).unwrap(), 0xCDEF);
        assert_eq!(m.read_word(0x30).unwrap(), 0x1234_5678);
    }

    #[test]
    fn ram_mirrors_physical_and_cached_uncached_segments() {
        let mut m = Ps1Memory::new();
        m.write_word(0x0000_0010, 0xAABB_CCDD).unwrap();
        assert_eq!(m.read_word(0x0020_0010).unwrap(), 0xAABB_CCDD);
        assert_eq!(m.read_word(0x8000_0010).unwrap(), 0xAABB_CCDD);
        assert_eq!(m.read_word(0xA000_0010).unwrap(), 0xAABB_CCDD);
    }

    #[test]
    fn bios_requires_external_image_and_is_read_only() {
        let mut m = Ps1Memory::new();
        assert_eq!(m.read8(BIOS_BASE), Err(CpuError::BiosNotLoaded));
        let image = vec![0x5A; BIOS_SIZE];
        m.load_bios(&image).unwrap();
        assert_eq!(m.read8(BIOS_BASE).unwrap(), 0x5A);
        assert_eq!(m.read8(BIOS_BASE + BIOS_SIZE as u32 - 1).unwrap(), 0x5A);
        assert!(matches!(m.write8(BIOS_BASE, 0), Err(CpuError::ReadOnlyAddress(_))));
        assert_eq!(m.load_bios(&[0; 16]), Err(CpuError::InvalidBiosSize(16)));
    }

    #[test]
    fn scratchpad_is_one_kibibyte_and_separate_from_ram() {
        let mut m = Ps1Memory::new();
        m.write_word(SCRATCHPAD_BASE, 0xDEAD_BEEF).unwrap();
        assert_eq!(m.read_word(SCRATCHPAD_BASE).unwrap(), 0xDEAD_BEEF);
        assert_eq!(m.read8(SCRATCHPAD_BASE + 1023).unwrap(), 0);
        assert_eq!(m.read8(SCRATCHPAD_BASE + 1024), Err(CpuError::AddressError(SCRATCHPAD_BASE + 1024)));
        assert_eq!(m.read_word(0).unwrap(), 0);
    }

    #[test]
    fn rejects_unaligned_and_unmapped_accesses() {
        let mut m = Ps1Memory::new();
        assert_eq!(m.read16(1), Err(CpuError::AddressError(1)));
        assert_eq!(m.write_word(2, 0), Err(CpuError::AddressError(2)));
        assert_eq!(m.read8(0x1F80_1000), Err(CpuError::AddressError(0x1F80_1000)));
    }

    #[test]
    fn cpu_can_execute_from_ps1_memory_map() {
        let mut m = Ps1Memory::new();
        m.write_word(0, 0x2401_002A).unwrap();
        let mut cpu = crate::cpu::CpuState::new(0);
        cpu.step(&mut m).unwrap();
        assert_eq!(cpu.reg(1), 42);
    }

    #[test]
    fn fast_word_access_preserves_ram_mirror_and_region_boundaries() {
        let mut m = Ps1Memory::new();
        m.write_word(RAM_SIZE as u32 - 4, 0x1234_5678).unwrap();
        assert_eq!(m.read_word(RAM_SIZE as u32 - 4).unwrap(), 0x1234_5678);
        assert_eq!(m.read_word(0x0020_0000 + RAM_SIZE as u32 - 4).unwrap(), 0x1234_5678);
        m.write_word(SCRATCHPAD_BASE + SCRATCHPAD_SIZE as u32 - 4, 0xAABB_CCDD).unwrap();
        assert_eq!(m.read_word(SCRATCHPAD_BASE + SCRATCHPAD_SIZE as u32 - 4).unwrap(), 0xAABB_CCDD);
    }
}
