//! 64K RAM: ROM loaded at 0x200, CHIP-8 font sprites at 0x50.
//! XO-CHIP Extended Memory (XO-ChipSpecification.md: "the COSMAC-VIP had a
//! 16-bit address space") — 64 KB, so the 17 KB chickenScratch.ch8 fits.

pub const RAM_SIZE: usize = 65536;
pub const FONTSTART: u16 = 0x50;
pub const ROMSTART: u16 = 0x200;

/// Standard CHIP-8 font sprites (Cowgod ref): 16 glyphs, 5 bytes each (8x5, top bits used).
pub const FONT_SET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x80, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

#[derive(Debug, PartialEq, Eq)]
pub enum RomError {
    RomTooLarge,
}

pub struct Memory {
    pub data: Vec<u8>,
}

impl Memory {
    pub fn new(rom: &[u8]) -> Result<Memory, RomError> {
        if rom.len() > RAM_SIZE - ROMSTART as usize {
            return Err(RomError::RomTooLarge);
        }
        let mut data = vec![0u8; RAM_SIZE];
        data[ROMSTART as usize..ROMSTART as usize + rom.len()].copy_from_slice(rom);
        data[FONTSTART as usize..FONTSTART as usize + FONT_SET.len()].copy_from_slice(&FONT_SET);
        Ok(Memory { data })
    }

    pub fn read(&self, addr: u16) -> u8 {
        self.data[addr as usize]
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        self.data[addr as usize] = value;
    }

    /// Big-endian 16-bit read (CHIP-8 convention).
    pub fn read16(&self, addr: u16) -> u16 {
        u16::from_be_bytes([self.read(addr), self.read(addr + 1)])
    }
}
