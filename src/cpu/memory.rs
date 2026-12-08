//! Interface de memória desacoplada da CPU para futura integração com o mapa do PS1.
use super::CpuError;

pub trait Memory {
    fn read_word(&mut self, address: u32) -> Result<u32, CpuError>;
    fn write_word(&mut self, address: u32, value: u32) -> Result<(), CpuError>;
}

/// RAM plana, little-endian, destinada somente a testes e programas mínimos.
#[derive(Debug, Clone)]
pub struct TestMemory { base: u32, bytes: Vec<u8> }

impl TestMemory {
    pub fn new(base: u32, size: usize) -> Self { Self { base, bytes: vec![0; size] } }

    fn offset(&self, address: u32) -> Result<usize, CpuError> {
        if address & 3 != 0 { return Err(CpuError::AddressError(address)); }
        let offset = address.checked_sub(self.base).ok_or(CpuError::AddressError(address))? as usize;
        if offset.checked_add(4).map_or(true, |end| end > self.bytes.len()) {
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
    fn read_word(&mut self, address: u32) -> Result<u32, CpuError> {
        let i = self.offset(address)?;
        Ok(u32::from_le_bytes(self.bytes[i..i + 4].try_into().expect("four bytes")))
    }
    fn write_word(&mut self, address: u32, value: u32) -> Result<(), CpuError> {
        let i = self.offset(address)?;
        self.bytes[i..i + 4].copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_and_writes_little_endian_words() {
        let mut memory = TestMemory::new(0x1000, 16);
        memory.write_word(0x1004, 0x1234_ABCD).unwrap();
        assert_eq!(memory.read_word(0x1004).unwrap(), 0x1234_ABCD);
    }
    #[test]
    fn rejects_unaligned_and_out_of_range_accesses() {
        let mut memory = TestMemory::new(0x1000, 8);
        assert!(matches!(memory.read_word(0x1001), Err(CpuError::AddressError(_))));
        assert!(matches!(memory.read_word(0x1008), Err(CpuError::AddressError(_))));
    }
}
