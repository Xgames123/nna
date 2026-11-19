use crate::insargs::{BigInsArg, BigInsArgDesc};

use super::{InsArg, InsArgDesc};

pub trait ConstArg {
    const NAME: &'static str;
    const VARIANTS: &'static [&'static str];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstArgDesc {
    pub name: &'static str,
    pub variants: &'static [&'static str],
}
impl ConstArgDesc {
    pub fn new<T: ConstArg>() -> Self {
        Self {
            name: T::NAME,
            variants: T::VARIANTS,
        }
    }
}

impl<T: ConstArg> InsArg for T {
    fn arg_desc(field_name: &'static str) -> super::InsArgDesc {
        InsArgDesc::new(
            field_name,
            super::InsArgType::Const(ConstArgDesc::new::<T>()),
        )
    }
}
impl<T: ConstArg> BigInsArg for T {
    fn arg_desc(field_name: &'static str) -> super::BigInsArgDesc {
        BigInsArgDesc(InsArgDesc::new(
            field_name,
            super::InsArgType::Const(ConstArgDesc::new::<T>()),
        ))
    }
}
