use std::rc::Rc;

use libnna::insargs::InsArgDesc;
use starryparse::Spanned;
use thiserror::Error;

use crate::{
    error::{AsmError, IntoAsmError},
    parse::source_code,
    source_code::SourceCode,
};

pub type Result<T, E = Spanned<ParseError>> = std::result::Result<T, E>;
pub type ParseResult<T, E = Spanned<ParseError>> = starryparse::ParseResult<T, E>;

#[derive(Debug, Error, PartialEq, Eq, Clone)]
pub enum ParseError {
    #[error("Expected an {0} bit literal value")]
    ExpectedLiteralNumber(usize),
    #[error("Invalid digit in literal number with radix {0}")]
    InvalidDigitInLiteral(u32),

    #[error("Expected an {0} bit value")]
    ExpectedValue(usize),
    #[error(
        "No value provided for the '{0}' parameter. Read the docs for more info about this instruction"
    )]
    ExpectedInstructionArg(InsArgDesc),

    #[error("Expected constant argument '{0}' Possible values are: {1:?}")]
    ExpectedConstArg(&'static str, &'static [&'static str]),
    #[error("Invalid constant argument value for argument: '{0}'")]
    InvalidConstArgVariant(&'static str),

    #[error("Label ref contains invalid characters.")]
    InvalidLabelRef,

    #[error("Expected {expected_bits} bit number but found a {got_bits} bit one")]
    InvalidBitCountInNumberLiteral {
        expected_bits: usize,
        got_bits: usize,
    },

    #[error("Can't use .arch after some operations have been parsed.")]
    ArchAfterInstruction,
    #[error("Unknown arch")]
    UnknownArch,

    #[error("Unknown instruction. See arch spec for available instructions")]
    UnknownInstruction,

    #[error("Expected string")]
    ExpectedString,
    #[error("No ending \" found")]
    ExpectedStringEnd,

    #[error("Unknown compiler directive")]
    UnknownDirective,
    #[error(
        "No value provided for the '{0}' parameter. Read the docs for more info about this compiler directive"
    )]
    ExpectedDirectiveArg(&'static str),

    #[error(
        "A full size ref can only be used for 8 bit values. Use .low or .high suffix to get a partial reference to the low or high part."
    )]
    RefDoesntFit,
    #[error("Partial label refs can only be used for 4 bit values.")]
    PartialRefDoesntFit,

    #[error("A reference is not allowed on a biased argument")]
    RefNotAllowedOnBiased,
}

impl IntoAsmError for Spanned<ParseError> {
    fn into_asm_error(self, source_code: SourceCode) -> AsmError {
        AsmError::new(source_code, self.span, self.to_string())
    }
}
