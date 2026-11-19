use crate::{
    insargs::{Bit2Nz, Bit4},
    isa,
    isa::common::{CalOp, Reg8},
};

isa! {
    pub Nna8v2 [banks] {
        //sin
            "nop"(0x00)(),
            "brk"(0x04)(),
            //? 0x08
            //? 0x0C
            "jmp"(0x01)("reg":Reg8,()),
            "mpb"(0x02)("bank":Reg8,()),
            "mdb"(0x03)("bank":Reg8,()),
        "eq"(0x10)("a":Reg8,"b":Reg8),
        "gt"(0x20)("a":Reg8,"b":Reg8),
        //flg
            "flf"(0x30)(), // 00
            "sef"(0x3C)(), // 11
            "clf"(0x34)(), // 01
        //? 0x4
        "bra"(0x50)("addr":Bit4),
        "mco"(0x60)("co":CalOp),
        "mwr"(0x70)("reg":Reg8,"addr":Reg8),
        "mrd"(0x80)("reg":Reg8,"addr":Reg8),
        "lil"(0x90)("val":Bit4),
        "lih"(0xA0)("val":Bit4),
        "mov"(0xB0)("dest":Reg8,"src":Reg8),
        "cal"(0xC0)("a":Reg8,"b":Reg8),
        "xor"(0xD0)("a":Reg8,"b":Reg8),
        "inc"(0xE0)("reg":Reg8,"amount":Bit2Nz),
        "dec"(0xF0)("reg":Reg8,"amount":Bit2Nz)

    }
}
