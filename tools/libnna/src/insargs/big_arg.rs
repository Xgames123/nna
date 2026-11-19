use std::fmt::Display;

use super::InsArgDesc;

#[derive(Clone, Copy)]
pub struct BigInsArgDesc(pub InsArgDesc);
pub trait IntoBig {
    fn into_big(self) -> BigInsArgDesc;
}
impl IntoBig for BigInsArgDesc {
    fn into_big(self) -> BigInsArgDesc {
        self
    }
}

impl Display for BigInsArgDesc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt_oparg(true, f)
    }
}
