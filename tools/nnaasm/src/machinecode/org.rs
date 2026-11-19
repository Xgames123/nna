use std::fmt::Display;

#[derive(Debug, Clone, Copy)]
pub struct Org {
    start_addr: u8,
    bank: u8,
    size: u8,
}
impl Display for Org {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            ".org {:#04x} ; size: {:#04x}",
            self.start_addr, self.size
        ))
    }
}
impl Org {
    pub fn new(bank: u8, start_addr: u8, size: u8) -> Self {
        Self {
            start_addr,
            bank,
            size,
        }
    }

    pub fn end_addr(self) -> u8 {
        self.start_addr + self.size
    }

    pub fn bank(&self) -> u8 {
        self.bank
    }
    pub fn start_addr(&self) -> u8 {
        self.start_addr
    }

    pub fn overlap(self, other: Org) -> bool {
        if other.start_addr < self.start_addr && other.end_addr() < self.start_addr {
            false
        } else if other.start_addr > self.end_addr() {
            false
        } else {
            true
        }
    }
}
