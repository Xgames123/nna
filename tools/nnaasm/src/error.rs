use starryparse::{Span, Spanned};
use std::rc::Rc;

const COLOR_RED: &'static str = "\x1b[31m";
const BOLD: &'static str = "\x1b[1m";
const RESET: &'static str = "\x1b[0m";

#[derive(Debug)]
pub struct AsmError<'a> {
    pub filename: Rc<str>,
    pub code: &'a str,
    pub span: Span,
    pub message: String,
}
impl<'a> AsmError<'a> {
    const VIEW_SIZE: usize = 2;

    fn write_gutter(out: &mut String, line_num: Option<usize>, gutter_size: usize) {
        match line_num {
            Some(lnum) => {
                for _ in Self::calc_gutter_size(lnum)..gutter_size {
                    out.push(' ');
                }
                out.push_str(&lnum.to_string());
            }
            None => {
                for _ in 0..gutter_size {
                    out.push(' ');
                }
            }
        };

        out.push_str(" | ");
    }
    fn calc_gutter_size(max_linenum: usize) -> usize {
        let mut digits = 0;
        let mut i = 1;
        while i <= max_linenum {
            digits += 1;
            i *= 10;
        }
        digits
    }

    fn linenum(code: &str, span: Span) -> usize {
        if span.start() == 0 {
            return 1;
        }
        code[..span.start()].lines().count()
    }

    fn in_window(linenum: usize, span_linenum: usize) -> bool {
        linenum >= span_linenum.saturating_sub(Self::VIEW_SIZE)
            && linenum <= span_linenum.saturating_add(Self::VIEW_SIZE)
    }

    pub fn print(&self) {
        let span_linenum = Self::linenum(self.code, self.span);
        let gutter_size = Self::calc_gutter_size(span_linenum.saturating_add(Self::VIEW_SIZE + 1));

        let mut out = String::new();

        let mut linenum = 0usize;
        let mut line_start = 0;
        for (i, char) in self.code.char_indices() {
            if char == '\n' {
                linenum += 1;
                let line = &self.code[line_start..i];
                let cur_line_start = line_start;
                line_start = i + 1; // +1 to skip the newline

                if !Self::in_window(linenum, span_linenum) {
                    continue;
                }

                Self::write_gutter(&mut out, Some(linenum), gutter_size);
                out.push_str(line);
                out.push('\n');

                if linenum == span_linenum {
                    let span_start_on_line =
                        usize::min(self.span.start().saturating_sub(cur_line_start), line.len());
                    let span_end_on_line =
                        usize::min(self.span.end().saturating_sub(cur_line_start), line.len());

                    dbg!(line_start, span_start_on_line, span_end_on_line);

                    Self::write_gutter(&mut out, None, gutter_size);
                    for _ in 0..span_start_on_line {
                        out.push(' ');
                    }
                    out.push_str(COLOR_RED);
                    let count = (span_end_on_line - span_start_on_line).max(1);
                    for _ in 0..count {
                        out.push('^');
                    }
                    out.push(' ');
                    out.push_str(&self.message);
                    out.push_str(RESET);
                    out.push('\n');
                }
            }
        }
        eprintln!(
            "{COLOR_RED}{BOLD}error:{RESET} {}:{}:{}\n{}",
            self.filename,
            span_linenum,
            self.span.start(),
            out
        )
    }
}
pub trait IntoAsmError {
    fn into_asm_error<'a>(self, code: &'a str, filename: Rc<str>) -> AsmError<'a>;
}

impl IntoAsmError for Spanned<std::io::Error> {
    fn into_asm_error<'a>(self, code: &'a str, filename: Rc<str>) -> AsmError<'a> {
        let message = match self.inner.kind() {
            std::io::ErrorKind::NotFound => "File not found".to_string(),
            _ => {
                format!("io error: {}", self.inner)
            }
        };
        AsmError {
            filename,
            code,
            span: self.span,
            message,
        }
    }
}

#[cfg(test)]
mod test {
    use starryparse::Span;

    use crate::error::AsmError;

    #[test]
    fn linenum_of_span() {
        assert_eq!(
            AsmError::linenum(
                r#"hello
        world"#,
                Span::from(0..10),
            ),
            1,
            "frist line at pos 0"
        );

        assert_eq!(
            AsmError::linenum(
                r#"hello
        world"#,
                Span::from(2..10),
            ),
            1,
            "frist line but not at pos 0"
        );

        assert_eq!(
            AsmError::linenum(
                r#"hello
        world"#,
                Span::from(7..10),
            ),
            2,
            "second line"
        )
    }
}
