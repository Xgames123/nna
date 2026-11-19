use starryparse::{Parser, Span, Spanned};

pub fn skip_whitespace_and_comments(parser: &mut Parser<'_>, multiline: bool) {
    parser.take_until_or_end(|c: char| !c.is_whitespace() && (c != '\n' || multiline));
    if parser.peek_char() == Some(';') {
        parser.take_until_or_end(|c| c == '\n');
    }
}

pub fn ident<'a>(parser: &mut Parser<'a>) -> Option<Parser<'a>> {
    parser.sandbox(|parser| {
        let token = parser.take_until_or_end(|c: char| c.is_whitespace());
        if token.str().starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        for char in token.str().chars() {
            if !char.is_alphanumeric() && char != '_' {
                return None;
            }
        }
        if token.str().len() == 0 {
            return None;
        }
        Some(token)
    })
}

/// Parses a text token (characters surrounded by whitespace)
pub fn text_token<'c>(parser: &mut Parser<'c>) -> Option<Parser<'c>> {
    skip_whitespace_and_comments(parser, false);
    let result = parser.take_until_or_end(|c: char| c.is_whitespace());
    if result.str().len() == 0 {
        return None;
    }
    Some(result)
}

pub trait AsSpanned: Sized {
    fn spanned(self, span: Span) -> Spanned<Self>;
}
impl<T> AsSpanned for T {
    fn spanned(self, span: Span) -> Spanned<Self> {
        Spanned::new(self, span)
    }
}

pub struct SpanTracker<'a, 'c> {
    parser: &'a Parser<'c>,
    start: usize,
}
impl<'a, 'c> SpanTracker<'a, 'c> {
    pub fn begin(parser: &'a Parser<'c>) -> Self {
        Self {
            start: parser.span().start(),
            parser: parser,
        }
    }

    pub fn end(self) -> Span {
        (self.start..self.parser.span().start()).into()
    }

    pub fn end_and_wrap<T>(self, t: T) -> Spanned<T> {
        Spanned::new(t, self.end())
    }
}
