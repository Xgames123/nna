mod extra_number_traits;
pub mod insargs;
pub mod isa;
mod usmol;

pub use extra_number_traits::*;
pub use usmol::*;

pub trait Isa: Sized + Copy {
    const BANKS: bool = false;

    fn try_from_str(str: &str) -> Option<Self>;
    fn args(self) -> InsArgs;
    fn name(self) -> &'static str;
}

macro_rules! isa_args_impl {
    ($([$arg:ident])*) => {
        $(
            isa_args!($arg)
        )*
    };
    (banks) => {
        const BANKS: bool = true;
    };
}
pub(crate) use isa_args_impl as isa_args;

macro_rules! isa_impl {
    ( $vis:vis $name:ident $([$arg:ident])*{ $($opname:literal($opcode:literal)$opargs:tt),*}) => {
        #[derive(Copy, Clone)]
        $vis struct $name(u8);
        impl crate::Isa for $name {
            fn try_from_str(str: &str) -> Option<Self> {
                if str.starts_with("?"){
                    return None;
                }
                match str {
                    $(
                        $opname => Some(Self($opcode)),
                    )*
                    _=>{None}
                }
            }

            fn args(self) -> crate::insargs::InsArgs {
                match self.0 {
                    $(
                        $opcode => crate::insargs::insargs!($opargs),
                    )*
                    _ => unreachable!(),
                }
            }
            fn name(self) -> &'static str {
                    match self.0 {
                        $(
                            $opcode => $opname,
                        )*
                        _ => unreachable!(),
                    }
            }
            crate::isa_args!($($arg),*);

        }

        impl $name {
            pub fn into_u8(self) -> u8 {
                self.0
            }
        }
        impl Into<u8> for $name {
            fn into(self) -> u8 {
                self.0
            }
        }
        impl std::ops::Deref for $name {
            type Target=u8;
            fn deref(&self) -> &u8 {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use crate::Isa;
                f.write_str(self.name())?;
                f.write_str(" ")?;
                self.args().fmt(f)
            }
        }

    };
}
pub(crate) use isa_impl as isa;

use crate::insargs::InsArgs;
