use super::ConstArgDesc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberEncoding {
    /// Standard encoding of binary values
    Unbiased,
    /// 1 is encoded as 0b00 2 as 0b01, ...
    OneBiased,
}
impl NumberEncoding {
    /// encodes the number using this encoding
    pub fn encode(self, number: u64) -> u64 {
        match self {
            Self::Unbiased => number,
            Self::OneBiased => number - 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsArgType {
    None,
    Number(NumberEncoding),
    Const(ConstArgDesc),
}
