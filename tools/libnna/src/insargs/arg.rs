use std::fmt::Display;

use super::{BigInsArgDesc, InsArgType, IntoBig, NumberEncoding};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InsArgDesc {
    pub desc: &'static str,
    pub ty: InsArgType,
}
impl InsArgDesc {
    pub fn new(desc: &'static str, ty: InsArgType) -> Self {
        Self { desc, ty }
    }
}

impl IntoBig for InsArgDesc {
    fn into_big(self) -> BigInsArgDesc {
        BigInsArgDesc(self)
    }
}

fn fmt_value(
    desc: &'static str,
    big: bool,
    encoding: NumberEncoding,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    f.write_str("{")?;
    f.write_str(desc)?;
    f.write_str(":")?;
    if big {
        f.write_str("4")?;
    } else {
        f.write_str("2")?;
    }
    f.write_str("bit")?;
    match encoding {
        NumberEncoding::OneBiased => f.write_str("nz")?,
        NumberEncoding::Unbiased => {}
    }
    f.write_str("}")?;
    Ok(())
}
impl InsArgDesc {
    pub fn fmt_oparg(&self, big: bool, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.ty {
            InsArgType::None => {}
            InsArgType::Number(encoding) => {
                fmt_value(self.desc, big, encoding, f)?;
            }
            InsArgType::Const(c) => {
                f.write_str("[")?;
                f.write_str(self.desc)?;
                f.write_str(":")?;
                f.write_str(c.name)?;
                f.write_str("]")?;
            }
        }
        Ok(())
    }
}
impl Display for InsArgDesc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.fmt_oparg(false, f)
    }
}
