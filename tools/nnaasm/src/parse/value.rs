use crate::parse::{
    error::{ParseError, Result},
    token::Token,
    utils::AsSpanned,
};
use libnna::{insargs::NumberEncoding, u2, u4, MaxValue};
use starryparse::Spanned;

pub type ValueToken8 = ValueToken<u8>;
pub type ValueToken4 = ValueToken<u4>;
pub type ValueToken2 = ValueToken<u2>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueToken<T> {
    LabelRef(Box<str>, RefType),
    Const(LiteralNumber<T>),
}
impl<T: MaxValue + TryFrom<u64, Error = Err>, Err: std::fmt::Debug> ValueToken<T> {
    pub fn from_token_expected(token: Spanned<Token>, encoding: NumberEncoding) -> Result<Self> {
        Ok(match token.inner {
            Token::LabelRef(name, ty) => {
                if ty.is_full() && T::BIT_COUNT != 8 {
                    return Err(ParseError::RefDoesntFit.spanned(token.span));
                }
                if ty.is_partial() && T::BIT_COUNT != 4 {
                    return Err(ParseError::PartialRefDoesntFit.spanned(token.span));
                }
                if encoding != NumberEncoding::Unbiased {
                    return Err(ParseError::RefNotAllowedOnBiased.spanned(token.span));
                }

                Self::LabelRef(name.into(), ty)
            }
            _ => match LiteralNumber::from_token(token.clone(), encoding)? {
                Some(l) => Self::Const(l),
                None => {
                    return Err(ParseError::ExpectedValue(T::BIT_COUNT as usize).spanned(token.span))
                }
            },
        })
    }

    pub fn from_token(token: Spanned<Token>, encoding: NumberEncoding) -> Result<Option<Self>> {
        match Self::from_token_expected(token, encoding) {
            Ok(v) => Ok(Some(v)),
            Err(Spanned {
                inner: ParseError::ExpectedValue(_),
                ..
            }) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiteralNumber<T>(pub T);

impl<T> std::ops::Deref for LiteralNumber<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<T: MaxValue + TryFrom<u64, Error = Err>, Err: std::fmt::Debug> LiteralNumber<T> {
    pub fn from_token(token: Spanned<Token>, encoding: NumberEncoding) -> Result<Option<Self>> {
        match Self::from_token_expected(token, encoding) {
            Ok(v) => Ok(Some(v)),
            Err(Spanned {
                inner: ParseError::ExpectedLiteralNumber(_),
                ..
            }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn from_token_expected(token: Spanned<Token>, encoding: NumberEncoding) -> Result<Self> {
        match token.inner {
            Token::Number { num, bit_count } => {
                if bit_count > T::BIT_COUNT as usize {
                    return Err(ParseError::InvalidBitCountInNumberLiteral {
                        expected_bits: T::BIT_COUNT as usize,
                        got_bits: bit_count,
                    }
                    .spanned(token.span));
                }
                Ok(Self(T::try_from(encoding.encode(num)).unwrap()))
            }
            _ => {
                return Err(
                    ParseError::ExpectedLiteralNumber(T::BIT_COUNT as usize).spanned(token.span)
                );
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefType {
    Full,
    Low,
    High,
}
impl RefType {
    ///Mask bits depending on the ref type.
    ///If 4 bit value put at the low end of the returning u8
    pub fn mask_low(self, value: u8) -> u8 {
        match self {
            RefType::Low => value & 0x0F,
            RefType::High => value >> 4 & 0x0F,
            RefType::Full => value,
        }
    }
    pub fn is_full(&self) -> bool {
        match self {
            Self::Full => true,
            _ => false,
        }
    }
    pub fn is_partial(&self) -> bool {
        match self {
            Self::Low | Self::High => true,
            _ => false,
        }
    }
}
