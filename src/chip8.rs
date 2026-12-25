pub struct Chip8 {
    // 4Kib of RAM
    pub memory: [u8; 4096],
    // from v0 to vF
    pub v: [u8; 16],
    pub pc: u16,
}

impl Chip8 {
    pub fn fetch_opcode(&self) -> Result<u16, &'static str> {
        let address = usize::from(self.pc);
        if address >= self.memory.len() - 1 {
            return Err("Opcode extends past the RAM");
        }

        Ok(u16::from_be_bytes([
            self.memory[address],
            self.memory[address + 1],
        ]))
    }
}
