pub mod common;
pub mod nna8v1;
pub mod nna8v2;
pub mod nna8v3;

#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Architecture {
    Nna8v1,
    Nna8v2,
}
impl Architecture {
    pub fn from_str(str: &str) -> Option<Self> {
        match str {
            "nna8v1" => Some(Self::Nna8v1),
            "nna8v2" => Some(Self::Nna8v2),
            _ => None,
        }
    }
    ///How many bytes of memory the arch can address
    pub fn addressable_size(self) -> usize {
        match self {
            Self::Nna8v1 => 256,
            Self::Nna8v2 => 65536,
        }
    }
}
