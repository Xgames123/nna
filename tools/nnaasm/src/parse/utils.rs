use starryparse::{ParseResult, Parser, Span, Spanned};

pub fn skip_whitespace_and_comments(parser: &mut Parser<'_>, multiline: bool) {
    parser.take_until_or_end(|c: char| !c.is_whitespace() && c != '\n');
    if parser.peek_char() == Some(';') {
        parser.take_until_or_end(|c| c == '\n');
    }
    if parser.peek_char() == Some('\n') && multiline {
        skip_whitespace_and_comments(parser, multiline);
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
pub trait ParserExt {
    fn track_span<F: FnOnce(&mut Self) -> R, R>(&mut self, f: F) -> Spanned<R>;
}
impl<'c> ParserExt for Parser<'c> {
    /// Runs the provided closure and returns a span that tracks the change the parser has made
    /// after running the closure.
    fn track_span<F: FnOnce(&mut Self) -> R, R>(&mut self, f: F) -> Spanned<R> {
        let begin = self.span().start();
        let result = f(self);
        let end = self.span().start();

        result.spanned(Span::from(begin..end))
    }
}

pub trait SpannedResultExt<T, E> {
    fn transpose(self) -> Result<Spanned<T>, Spanned<E>>;

    fn transpose_ok(self) -> Result<Spanned<T>, E>;
    fn transpose_err(self) -> Result<T, Spanned<E>>;
}

impl<T, E> SpannedResultExt<T, E> for Spanned<Result<T, E>> {
    /// Transposes a `Spanned` `Result` to a `Result` with a `Spanned` `Err` and `Ok` variant
    fn transpose(self) -> Result<Spanned<T>, Spanned<E>> {
        let Spanned { span, inner } = self;
        inner.map(|t| t.spanned(span)).map_err(|e| e.spanned(span))
    }

    /// Transposes a `Spanned` `Result` to a `Result` with a `Spanned` `Ok` variant
    fn transpose_ok(self) -> Result<Spanned<T>, E> {
        let Spanned { span, inner } = self;
        inner.map(|t| t.spanned(span))
    }
    /// Transposes a `Spanned` `Result` to a `Result` with a `Spanned` `Err` variant
    fn transpose_err(self) -> Result<T, Spanned<E>> {
        let Spanned { span, inner } = self;
        inner.map_err(|t| t.spanned(span))
    }
}

pub trait SpannedOptionExt<T> {
    fn transpose(self) -> Option<Spanned<T>>;
}

impl<T> SpannedOptionExt<T> for Spanned<Option<T>> {
    /// Transposes a `Spanned` `Option` an option of a `Spanned` T
    fn transpose(self) -> Option<Spanned<T>> {
        let Spanned { span, inner } = self;
        inner.map(|t| t.spanned(span))
    }
}

pub trait SpannedParseResult<T, E> {
    /// Transposes a `Spanned` `ParseResult` to a `ParseResult` with a `Spanned` `Ok(Some())` variant
    fn transpose_parse_result(self) -> ParseResult<Spanned<T>, E>;
}

impl<T, E> SpannedParseResult<T, E> for Spanned<ParseResult<T, E>> {
    /// Transposes a `Spanned` `ParseResult` to a `ParseResult` with a `Spanned` `Ok(Some())` variant
    fn transpose_parse_result(self) -> ParseResult<Spanned<T>, E> {
        self.transpose_ok().map(|o| o.transpose())
    }
}

pub fn intersect_spans(me: Span, other: Span) -> Option<Span> {
    let start = me.start().max(other.start());
    let end = me.end().min(other.end());
    if end < start {
        return None;
    }
    Some((start..end).into())
}

pub trait ConvexSpan {
    /// Computes the span that contains all spans of the iterator. If the iterator is empty returns
    /// None
    fn convex_span(self) -> Option<Span>;
}
impl<I: IntoIterator<Item = Span>> ConvexSpan for I {
    fn convex_span(self) -> Option<Span> {
        let mut iter = self.into_iter();
        let first_span = iter.next()?;
        let mut convex_hull = first_span;
        for span in iter {
            if convex_hull.start() > span.start() {
                convex_hull = Span::from(span.start()..convex_hull.end());
            }
            if convex_hull.end() < span.end() {
                convex_hull = Span::from(convex_hull.start()..span.end());
            }
        }
        Some(convex_hull)
    }
}

#[cfg(test)]
mod test {
    use starryparse::Parser;

    #[test]
    fn skip_whitespace_and_comments() {
        let mut p = Parser::new("\n \n  hello");
        super::skip_whitespace_and_comments(&mut p, true);
        assert_eq!(p.str(), "hello", "normal whitespace");

        let mut p = Parser::new("hello");
        super::skip_whitespace_and_comments(&mut p, true);
        assert_eq!(p.str(), "hello", "no whitespace");

        let mut p = Parser::new("; i am comment\nhello");
        super::skip_whitespace_and_comments(&mut p, true);
        assert_eq!(p.str(), "hello", "comment");
    }
}
