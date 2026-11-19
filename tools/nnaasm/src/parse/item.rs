use libnna::{insargs::NumberEncoding, isa::Architecture, MaxValue};
use std::{path::PathBuf, str::FromStr};

use crate::parse::{
    ctx::ParseContext,
    error::Result,
    instruction::InstructionToken,
    token::Token,
    utils::{skip_whitespace_and_comments, AsSpanned},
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
        skip_whitespace_and_comments(parser, true);
        if let Some(directive) = Self::parse_compiler_directive(parser)? {
            return Ok(Some(directive));
        }

        Ok(InstructionToken::parse(parser, ctx.current_arch)?
            .map(|i| Item::Instruction(i.inner).spanned(i.span)))
    }

    fn parse_compiler_directive<'a>(parser: &mut Parser) -> Result<Option<Spanned<Item>>> {
        let mut fork = parser.fork();
        let Some(Spanned {
            span,
            inner: Token::CompilerDirective(directive),
        }) = Token::parse(&mut fork)?
        else {
            return Ok(None);
        };
        *parser = fork;

        skip_whitespace_and_comments(parser, true);
        dbg!(directive);
        match directive {
            "org" => {
                let addr = Self::parse_expected_number(parser, "addr", span)?;
                return Ok(Some(Spanned::new(
                    Item::Org(addr.inner.0).into(),
                    Span::from(span.start()..addr.span.end()),
                )));
            }
            "bank" => {
                let addr = Self::parse_expected_number(parser, "addr", span)?;
                return Ok(Some(Spanned::new(
                    Item::Bank(addr.inner.0).into(),
                    Span::from(span.start()..addr.span.end()),
                )));
            }
            "reachable" => {
                let start = Self::parse_expected_value(parser, "start", span)?;

                return Ok(Some(Spanned::new(
                    Item::Reachable(start.inner).into(),
                    Span::from(span.start()..start.span.end()),
                )));
            }
            "include_bytes" => {
                let path_str = Self::parse_expected_string(parser, "path", span)?;
                let path = PathBuf::from_str(&path_str.inner).unwrap();
                return Ok(Some(Spanned::new(
                    Item::IncludeBytes(path),
                    Span::from(span.start()..path_str.span.end()),
                )));
            }
            "arch" => {
                let arch_str = Self::parse_expected_string(parser, "arch", span)?;
                let arch = Architecture::from_str(arch_str.inner)
                    .ok_or(ParseError::UnknownArch.spanned(arch_str.span))?;
                return Ok(Some(Spanned::new(
                    Item::Arch(arch),
                    Span::from(span.start()..arch_str.span.end()),
                )));
            }
            _ => {
                return Err(ParseError::UnknownDirective.spanned(span));
            }
        }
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
    use libnna::isa::Architecture;
    use starryparse::{Parser, Span, Spanned};

    use crate::parse::{ctx::ParseContext, item::Item};

    #[test]
    fn parse_string_expected() {
        let mut parser = Parser::new(r#""hello world""#);
        assert_eq!(
            Item::parse_expected_string(&mut parser, "test", Span::NULL),
            Ok(Spanned::new("hello world", Span::from(1..12)))
        );
    }

    #[test]
    fn parse_arch_directive() {
        let mut parser = Parser::new(
            r#"
        .arch "nna8v2"
        "#,
        );
        assert_eq!(
            Item::parse(&mut parser, &mut ParseContext::new(Architecture::Nna8v2)),
            Ok(Some(Spanned::new(
                Item::Arch(Architecture::Nna8v2),
                Span::from(1..14)
            )))
        );
    }
}
