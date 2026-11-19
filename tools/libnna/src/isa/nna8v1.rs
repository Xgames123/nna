use crate::{insargs::Bit4, isa, isa::common::Reg8};

isa! {
    pub Nna8v1 {
        // zero
            "nop"(0x00)(),
            "brk"(0x04)(),
            "flf"(0x08)(),
            "clf"(0x0C)(),
            "jmp"(0x01)("addr":Reg8,()),
            "inc"(0x02)("reg":Reg8,()),
            "dec"(0x03)("reg":Reg8,()),
        "lil"(0x10)("value":Bit4),
        "lih"(0x20)("value":Bit4),
        "mwr"(0x30)("reg":Reg8,"addr":Reg8),
        "mrd"(0x40)("reg":Reg8,"addr":Reg8),
        "mov"(0x50)("dest":Reg8, "source":Reg8),
        "bra"(0x60)("addr":Bit4),
        "rol"(0x70)("a":Reg8, "b":Reg8),
        "eq" (0x80)("a":Reg8, "b":Reg8),
        "gt" (0x90)("a":Reg8, "b":Reg8),
        "add"(0xA0)("source":Reg8, "a":Reg8),
        "mul"(0xB0)("source":Reg8, "a":Reg8),
        "and"(0xC0)("source":Reg8, "a":Reg8),
        "not"(0xD0)("a":Reg8, "b":Reg8),
        "or" (0xE0)("source":Reg8, "a":Reg8),
        "xor"(0xF0)("source":Reg8, "a":Reg8)
    }

}
