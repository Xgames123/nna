use starryparse::{Parser, Spanned, parse_any};

use crate::parse::{
    error::Result,
    token::{
        label_refs::parse_label_ref,
        literals::{parse_literal_number, parse_literal_str},
    },
    utils::{AsSpanned, ident, skip_whitespace_and_comments, text_token},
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
        skip_whitespace_and_comments(parser, true);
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

#[cfg(test)]
mod test {
    use starryparse::{Parser, Span, Spanned};

    use crate::parse::token::Token;

    #[test]
    fn parse_compiler_directive_token() {
        let mut parser = Parser::new(" .cd ");
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(
                Token::CompilerDirective("cd"),
                Span::from(1..4)
            ))),
            "Whitespace"
        );

        let mut parser = Parser::new(".cd");
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(
                Token::CompilerDirective("cd"),
                Span::from(0..3)
            ))),
            "No whitespace"
        );
    }

    #[test]
    fn parse_string_token() {
        let mut parser = Parser::new(r#" "s" "#);
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(Token::String("s"), Span::from(1..4)))),
            "Whitespace"
        );

        let mut parser = Parser::new(r#""s""#);
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(Token::String("s"), Span::from(0..3)))),
            "No whitespace"
        );
    }

    #[test]
    fn parse_multiple_tokens() {
        let mut parser = Parser::new(r#".cd "str""#);
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(
                Token::CompilerDirective("cd"),
                Span::from(0..3)
            ))),
            "First token"
        );
        assert_eq!(
            Token::parse(&mut parser),
            Ok(Some(Spanned::new(Token::String("str"), Span::from(4..9)))),
            "Second token"
        );
    }
}
