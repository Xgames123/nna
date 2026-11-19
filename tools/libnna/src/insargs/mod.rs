mod arg;
pub mod args;
mod big_arg;
mod const_arg;
mod macros;
mod ty;

pub use {arg::*, args::*, big_arg::*, const_arg::*, macros::insargs, ty::*};

pub trait InsArg {
    fn arg_desc(field_name: &'static str) -> InsArgDesc;
}
pub trait BigInsArg {
    fn arg_desc(field_name: &'static str) -> BigInsArgDesc;
}

impl InsArg for () {
    fn arg_desc(field_name: &'static str) -> InsArgDesc {
        InsArgDesc::new(field_name, InsArgType::None)
    }
}
impl BigInsArg for () {
    fn arg_desc(field_name: &'static str) -> BigInsArgDesc {
        BigInsArgDesc(InsArgDesc::new(field_name, InsArgType::None))
    }
}

pub struct Bit2;
impl InsArg for Bit2 {
    fn arg_desc(field_name: &'static str) -> InsArgDesc {
        InsArgDesc::new(field_name, InsArgType::Number(NumberEncoding::Unbiased))
    }
}
pub struct Bit2Nz;
impl InsArg for Bit2Nz {
    fn arg_desc(field_name: &'static str) -> InsArgDesc {
        InsArgDesc::new(field_name, InsArgType::Number(NumberEncoding::OneBiased))
    }
}

pub struct Bit4;

impl BigInsArg for Bit4 {
    fn arg_desc(field_name: &'static str) -> BigInsArgDesc {
        BigInsArgDesc(InsArgDesc::new(
            field_name,
            InsArgType::Number(NumberEncoding::Unbiased),
        ))
    }
}
