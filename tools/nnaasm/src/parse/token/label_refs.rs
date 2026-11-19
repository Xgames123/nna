use starryparse::{Parser, Spanned};

use crate::parse::{error::Result, token::Token, utils::text_token, value::RefType};

pub fn parse_label_ref<'c>(parser: &mut Parser<'c>) -> Result<Option<Spanned<Token<'c>>>> {
    let mut fork = parser.fork();
    let Some(token) = text_token(&mut fork) else {
        return Ok(None);
    };
    if !token.str().starts_with("&") {
        return Ok(None);
    }
    *parser = fork;

    let token_str = &token.str()[1..];
    let (token_str, ref_type) = if let Some(token_str) = token_str.strip_suffix(".low") {
        (token_str, RefType::Low)
    } else if let Some(token_str) = token_str.strip_suffix(".high") {
        (token_str, RefType::High)
    } else {
        (token_str, RefType::Full)
    };
    return Ok(Some(Spanned::new(
        Token::LabelRef(token_str.into(), ref_type),
        token.span(),
    )));
}
