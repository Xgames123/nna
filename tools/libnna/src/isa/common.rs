use crate::insargs::ConstArg;

#[derive(Clone, Copy)]
pub struct Reg8;
impl ConstArg for Reg8 {
    const NAME: &'static str = "reg";
    const VARIANTS: &'static [&'static str] = &["r0", "r1", "r2", "r3"];
}
pub struct CalOp;
impl ConstArg for CalOp {
    const NAME: &'static str = "co";
    const VARIANTS: &'static [&'static str] = &[
        "add", "sub", "mul", "div", "shl", "shr", "rol", "ror", "and", "or", "not", "mod",
    ];
}
