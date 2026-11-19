use std::fmt::Display;

use super::{BigInsArgDesc, InsArgDesc};

#[derive(Clone, Copy)]
pub enum InsArgs {
    Big(BigInsArgDesc),
    Dual(InsArgDesc, InsArgDesc),
}
impl Display for InsArgs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Big(a) => a.fmt(f)?,
            Self::Dual(a, b) => {
                a.fmt(f)?;
                f.write_str(" ")?;
                b.fmt(f)?;
            }
        }
        Ok(())
    }
}
