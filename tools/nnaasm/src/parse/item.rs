use libnna::{MaxValue, insargs::NumberEncoding, isa::Architecture};
use std::{path::PathBuf, str::FromStr};

use crate::parse::{
    ctx::ParseContext,
    error::{ParseResult, Result},
    instruction::InstructionToken,
    token::Token,
    utils::{AsSpanned, ParserExt, SpannedParseResult, skip_whitespace_and_comments},
    value::{LiteralNumber, ValueToken},
};
use starryparse::{Parser, Span, Spanned};

use super::error::ParseError;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Item {
    LabelDef(Box<str>),
    Org(u8),
    Value(ValueToken<u8>),
    Reachable(ValueToken<u8>),
    Bank(u8),
    Bytes(Vec<u8>),
    Instruction(InstructionToken),
    Arch(Architecture),
    IncludeBytes(PathBuf),
}
impl Item {
    pub fn parse<'a>(
        parser: &mut Parser<'a>,
        ctx: &mut ParseContext,
    ) -> Result<Option<Spanned<Self>>> {
        if let Some(directive) = Self::parse_compiler_directive(parser)? {
            return Ok(Some(directive));
        }

        Ok(InstructionToken::parse(parser, ctx.current_arch)?
            .map(|i| Item::Instruction(i.inner).spanned(i.span)))
    }

    fn parse_compiler_directive<'a>(parser: &mut Parser) -> ParseResult<Spanned<Item>> {
        skip_whitespace_and_comments(parser, true);
        parser
            .track_span(|parser| {
                let Some((directive, span)) = parser.sandbox_result::<_, Spanned<ParseError>>(
                    |parser| match Token::parse(parser)? {
                        Some(Spanned {
                            inner: Token::CompilerDirective(directive),
                            span,
                        }) => Ok(Some((directive, span))),
                        _ => Ok(None),
                    },
                )?
                else {
                    return Ok(None);
                };

                match directive {
                    "org" => {
                        let addr = Self::parse_expected_number(parser, "addr", span)?;
                        return Ok(Some(Item::Org(addr.inner.0).into()));
                    }
                    "bank" => {
                        let addr = Self::parse_expected_number(parser, "addr", span)?;
                        return Ok(Some(Item::Bank(addr.inner.0).into()));
                    }
                    "reachable" => {
                        let start = Self::parse_expected_value(parser, "start", span)?;

                        return Ok(Some(Item::Reachable(start.inner).into()));
                    }
                    "include_bytes" => {
                        let path_str = Self::parse_expected_string(parser, "path", span)?;
                        let path = PathBuf::from_str(&path_str.inner).unwrap();
                        return Ok(Some(Item::IncludeBytes(path)));
                    }
                    "arch" => {
                        let arch_str = Self::parse_expected_string(parser, "arch", span)?;
                        let arch = Architecture::from_str(arch_str.inner)
                            .ok_or(ParseError::UnknownArch.spanned(arch_str.span))?;
                        return Ok(Some(Item::Arch(arch)));
                    }
                    _ => {
                        return Err(ParseError::UnknownDirective.spanned(span));
                    }
                }
            })
            .transpose_parse_result()
    }

    fn parse_expected_string<'c>(
        parser: &mut Parser<'c>,
        name: &'static str,
        directive: Span,
    ) -> Result<Spanned<&'c str>> {
        let token = Self::parse_expected_arg(parser, name, directive)?;
        match token.inner {
            Token::String(s) => Ok(s.spanned(token.span)),
            _ => Err(ParseError::ExpectedString.spanned(token.span)),
        }
    }

    fn parse_expected_value<'c, T: MaxValue + TryFrom<u64, Error = Err>, Err: std::fmt::Debug>(
        parser: &mut Parser<'c>,
        name: &'static str,
        directive: Span,
    ) -> Result<Spanned<ValueToken<T>>> {
        let token = Self::parse_expected_arg(parser, name, directive)?;
        Ok(
            ValueToken::<T>::from_token_expected(token.clone(), NumberEncoding::Unbiased)?
                .spanned(token.span),
        )
    }

    fn parse_expected_number<'c, T: MaxValue + TryFrom<u64, Error = Err>, Err: std::fmt::Debug>(
        parser: &mut Parser<'c>,
        name: &'static str,
        directive: Span,
    ) -> Result<Spanned<LiteralNumber<T>>> {
        let token = Self::parse_expected_arg(parser, name, directive)?;
        Ok(
            LiteralNumber::<T>::from_token_expected(token.clone(), NumberEncoding::Unbiased)?
                .spanned(token.span),
        )
    }

    fn parse_expected_arg<'c>(
        parser: &mut Parser<'c>,
        name: &'static str,
        directive: Span,
    ) -> Result<Spanned<Token<'c>>, Spanned<ParseError>> {
        let value = Token::parse(parser)?;
        Ok(value.ok_or(ParseError::ExpectedDirectiveArg(name).spanned(directive))?)
    }
}

#[cfg(test)]
mod test {
    use libnna::{
        Isa,
        isa::{Architecture, nna8v2::Nna8v2},
    };
    use starryparse::{Parser, Span, Spanned};

    use crate::parse::{
        ctx::ParseContext, error::ParseError, instruction::InstructionToken, item::Item,
    };

    #[test]
    fn parse_string_expected() {
        let mut parser = Parser::new(r#""hello world""#);
        assert_eq!(
            Item::parse_expected_string(&mut parser, "test", Span::NULL),
            Ok(Spanned::new("hello world", Span::from(0..13)))
        );
    }

    #[test]
    fn parse_arch_directive() {
        let code = r#" .arch "nna8v2""#;
        let mut parser = Parser::new(code);

        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Ok(Some(Spanned::new(
                Item::Arch(Architecture::Nna8v2),
                Span::from(1..15)
            )))
        );
    }

    #[test]
    fn parse_org_directive() {
        let code = r#" .org 0x67"#;
        let mut parser = Parser::new(code);

        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Ok(Some(Spanned::new(Item::Org(0x67), Span::from(1..10)))),
            "whitespace"
        );

        let code = r#".org 0x67"#;
        let mut parser = Parser::new(code);

        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Ok(Some(Spanned::new(Item::Org(0x67), Span::from(0..9)))),
            "no whitespace"
        );
    }

    #[test]
    fn parse_instruction() {
        let code = r#" mov r0 r0"#;
        let mut parser = Parser::new(code);

        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Ok(Some(Spanned::new(
                Item::Instruction(InstructionToken::Full(
                    *Nna8v2::try_from_str("mov").unwrap()
                )),
                Span::from(1..10)
            )))
        );
    }

    #[test]
    fn invalid_instruction() {
        let code = r#" abakaba r0 r0"#;
        let mut parser = Parser::new(code);

        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Err(Spanned::new(
                ParseError::UnknownInstruction,
                Span::from(1..8)
            ))
        );
    }
}
