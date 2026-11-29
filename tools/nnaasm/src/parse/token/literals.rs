use starryparse::{Parser, Span, Spanned, parse_any};

use crate::parse::{
    error::{ParseError, Result},
    token::Token,
    utils::AsSpanned,
};

pub fn parse_literal_number<'c>(parser: &mut Parser<'c>) -> Result<Option<Spanned<Token<'c>>>> {
    parse_any!(
        parser,
        |parser| parse_radix_number(parser, "0x", 16),
        |parser| parse_radix_number(parser, "0b", 2)
    )
}

fn parse_radix_number<'c>(
    parser: &mut Parser<'c>,
    prefix: &str,
    radix: u32,
) -> Result<Option<Spanned<Token<'c>>>> {
    let start = parser.span().start();
    if let None = parser.take(prefix) {
        return Ok(None);
    }
    let str = parser.take_until_or_end(|c: char| !c.is_ascii_alphanumeric() && c != '_');

    let mut num: u64 = 0;
    let mut i: usize = 0;
    for (char_i, char) in str.str().char_indices().rev() {
        if char == '_' {
            continue;
        }
        num |= (char
            .to_digit(radix)
            .ok_or(ParseError::InvalidDigitInLiteral(radix).spanned(Span::from(
                str.span().start() + char_i..str.span().start() + char_i + char.len_utf8(),
            )))? as u64)
            << i;
        i += 4;
    }
    Ok(Some(
        Token::Number { num, bit_count: i }.spanned(Span::from(start..parser.span().start())),
    ))
}

// fn parse_bin<'c>(parser: &mut Parser<'c>) -> Result<Option<Spanned<Token<'c>>>> {
//     let start = parser.span().start();
//     if let None = parser.take("0b") {
//         return Ok(None);
//     }
//     let str = parser.take_until_or_end(|c: char| !c.is_ascii_alphanumeric() && c != '_');
//
//     let mut num: u64 = 0;
//     let mut i: u64 = 0;
//     for bit in str.str().chars().rev() {
//         match bit {
//             '0' => {
//                 i += 1;
//             }
//             '1' => {
//                 num |= 0b1 << i;
//                 i += 1;
//             }
//             '_' => {}
//             _ => {
//                 return Ok(None);
//             }
//         }
//     }
//     Ok(Some(
//         Token::Number {
//             num,
//             bit_count: i as usize,
//         }
//         .spanned(Span::from(start..parser.span().start())),
//     ))
// }

pub fn parse_literal_str<'c>(parser: &mut Parser<'c>) -> Result<Option<Spanned<Token<'c>>>> {
    if let None = parser.take('"') {
        return Ok(None);
    };

    let str = parser.take_until(|c| c == '"' || c == '\n');

    let ending_quote = parser.take('"');

    let Some(str) = str.as_ref().filter(|_| ending_quote.is_some()) else {
        return Err(
            ParseError::ExpectedStringEnd.spanned(str.map(|s| s.span()).unwrap_or(parser.span()))
        );
    };

    let expanded_span = Span::from(str.span().start() - 1..str.span().end() + 1);
    Ok(Some(Token::String(str.str()).spanned(expanded_span)))
}

#[cfg(test)]
mod test {
    use starryparse::{Parser, Span, Spanned};

    use crate::parse::token::{Token, literals::parse_literal_str};

    #[test]
    fn parse_string() {
        let mut parser = Parser::new(r#""hello world""#);
        assert_eq!(
            parse_literal_str(&mut parser),
            Ok(Some(Spanned::new(
                Token::String("hello world"),
                Span::from(0..13)
            )))
        );
    }
}
