use starryparse::{parse_any, Parser, Spanned};

use crate::parse::{
    error::Result,
    token::{
        label_refs::parse_label_ref,
        literals::{parse_literal_number, parse_literal_str},
    },
    utils::{ident, text_token, AsSpanned},
    value::RefType,
};

mod label_refs;
mod literals;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token<'c> {
    String(&'c str),
    Number { num: u64, bit_count: usize },
    Ident(&'c str),
    LabelRef(&'c str, RefType),
    CompilerDirective(&'c str),
}

impl<'c> Token<'c> {
    pub fn as_ident(&self) -> Option<&'c str> {
        match self {
            Self::Ident(i) => Some(i),
            _ => None,
        }
    }

    pub fn parse(parser: &mut Parser<'c>) -> Result<Option<Spanned<Self>>> {
        parse_any!(
            parser,
            parse_literal_number,
            parse_literal_str,
            parse_label_ref,
            Self::compiler_directive,
            Self::parse_ident
        )
    }
    fn compiler_directive(parser: &mut Parser<'c>) -> Result<Option<Spanned<Self>>> {
        let mut fork = parser.fork();
        let Some(token) = text_token(&mut fork) else {
            return Ok(None);
        };
        if !token.str().starts_with(".") {
            return Ok(None);
        }
        *parser = fork;
        Ok(Some(Spanned::new(
            Self::CompilerDirective(&token.str()[1..]),
            token.span(),
        )))
    }

    fn parse_ident(parser: &mut Parser<'c>) -> Result<Option<Spanned<Self>>> {
        let Some(ident) = ident(parser) else {
            return Ok(None);
        };
        Ok(Some(Self::Ident(ident.str()).spanned(ident.span())))
    }
}
