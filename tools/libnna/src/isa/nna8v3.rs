use crate::{
    insargs::{Bit2, Bit2Nz, Bit4},
    isa,
    isa::common::{CalOp, Reg8},
};

isa! {
    pub Nna8v3 [banks] {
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
        //brc
            "bfs"(0x30)("count":Bit2,()),
            "bbs"(0x31)("count":Bit2,()),
            "bfr"(0x32)("count":Bit2,()),
            "bbr"(0x33)("count":Bit2,()),
        "jf"(0x40)("count":Bit4),
        "jb"(0x40)("count":Bit4),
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
