use libnna::{
    Isa,
    insargs::{ConstArgDesc, InsArgDesc, InsArgType, InsArgs},
    isa::{Architecture, nna8v1::Nna8v1, nna8v2::Nna8v2},
};
use starryparse::{Parser, Span, Spanned};

use crate::parse::{
    error::{ParseError, ParseResult, Result},
    token::Token,
    utils::{AsSpanned, ParserExt, SpannedParseResult},
    value::{RefType, ValueToken, ValueToken2, ValueToken4},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionToken {
    Full(u8),
    LabelRef(u8, Box<str>, RefType),
}
impl InstructionToken {
    fn full_or<E>(self, e: E) -> std::result::Result<u8, E> {
        match self {
            Self::Full(v) => Ok(v),
            Self::LabelRef(_, _, _) => Err(e),
        }
    }

    pub fn full(self) -> u8 {
        match self {
            Self::Full(v) => v,
            Self::LabelRef(_, _, _) => {
                panic!("BUG: Tried to create a full instruction token form a ref")
            }
        }
    }

    pub fn parse<'c>(parser: &mut Parser<'c>, arch: Architecture) -> Result<Option<Spanned<Self>>> {
        match arch {
            Architecture::Nna8v1 => Self::parse_with_arch::<Nna8v1>(parser),
            Architecture::Nna8v2 => Self::parse_with_arch::<Nna8v2>(parser),
        }
    }

    pub fn parse_with_arch<'c, ISA: Isa + Into<u8>>(
        parser: &mut Parser<'c>,
    ) -> ParseResult<Spanned<Self>> {
        parser
            .track_span(|parser| {
                parser.sandbox_result(|parser| {
                    let token = match Token::parse(parser)? {
                        Some(Spanned {
                            span,
                            inner: Token::Ident(ins),
                        }) => ins.spanned(span),
                        _ => return Ok(None),
                    };

                    let ins = Spanned::new(
                        ISA::try_from_str(token.inner)
                            .ok_or(ParseError::UnknownInstruction.spanned(token.span))?,
                        token.span,
                    );
                    Ok(match ins.inner.args() {
                        InsArgs::Big(a) => {
                            let ins_arg = Self::parse_insarg(ins.clone(), a.0, true, parser)?;
                            Some(match ins_arg.inner {
                                InstructionToken::Full(v) => {
                                    InstructionToken::Full(ins.inner.into() | v)
                                }
                                InstructionToken::LabelRef(v, name, ty) => {
                                    InstructionToken::LabelRef(ins.inner.into() | v, name, ty)
                                }
                            })
                        }
                        InsArgs::Dual(a, b) => {
                            let a = Self::parse_insarg(ins.clone(), a, false, parser)?;
                            let b = Self::parse_insarg(ins.clone(), b, false, parser)?;

                            Some(InstructionToken::Full(
                                ins.inner.into() | a.inner.full() << 2 | b.inner.full(),
                            ))
                        }
                    })
                })
            })
            .transpose_parse_result()
    }

    fn parse_insarg<'c, ISA: Isa>(
        ins: Spanned<ISA>,
        arg: InsArgDesc,
        big: bool,
        parser: &mut Parser<'c>,
    ) -> Result<Spanned<Self>> {
        match arg.ty {
            InsArgType::None => Ok(Spanned::new(
                InstructionToken::Full(0),
                Span::from(ins.span.end()..ins.span.end()),
            )),
            InsArgType::Const(c) => {
                let value = Self::parse_expected_arg(parser, &arg, ins)?;
                let arg = Self::constarg_from_token(c, value)?;
                Ok(InstructionToken::Full(arg.inner).spanned(arg.span))
            }
            InsArgType::Number(encoding) => {
                let token = Self::parse_expected_arg(parser, &arg, ins)?;
                if big {
                    let vt = ValueToken4::from_token_expected(token.clone(), encoding)?;
                    let instruction_token = match vt {
                        ValueToken4::Const(value) => InstructionToken::Full(value.into_low()),
                        ValueToken4::LabelRef(name, ref_type) => {
                            InstructionToken::LabelRef(0, name, ref_type)
                        }
                    };
                    Ok(instruction_token.spanned(token.span))
                } else {
                    Ok(
                        match ValueToken2::from_token_expected(token.clone(), encoding)? {
                            ValueToken2::Const(v) => InstructionToken::Full(v.into_low()),
                            ValueToken::LabelRef(_, _) => {
                                unreachable!()
                            }
                        }
                        .spanned(token.span),
                    )
                }
            }
        }
    }

    fn parse_expected_arg<'c, ISA: Isa>(
        parser: &mut Parser<'c>,
        desc: &InsArgDesc,
        instruction: Spanned<ISA>,
    ) -> Result<Spanned<Token<'c>>, Spanned<ParseError>> {
        let value = Token::parse(parser)?;
        Ok(value
            .ok_or(ParseError::ExpectedInstructionArg(desc.clone()).spanned(instruction.span))?)
    }

    fn constarg_from_token(
        desc: ConstArgDesc,
        token: Spanned<Token>,
    ) -> Result<Spanned<u8>, Spanned<ParseError>> {
        let ident = token
            .as_ident()
            .ok_or(ParseError::ExpectedConstArg(desc.name, desc.variants).spanned(token.span))?;

        for (i, var) in desc.variants.iter().enumerate() {
            if *var == "?" {
                continue;
            }
            if *var == ident {
                return Ok(Spanned::new(i as u8, token.span));
            }
        }
        Err(ParseError::InvalidConstArgVariant(desc.name).spanned(token.span))
    }
}
