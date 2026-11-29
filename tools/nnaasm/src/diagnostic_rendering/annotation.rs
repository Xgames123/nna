use starryparse::Span;
use starryparse::{Parser, Spanned};
use std::fmt::Display;
use std::fmt::{self, Arguments, Formatter};
use std::ops::Range;
use std::rc::Rc;

use crate::diagnostic_rendering::VIEW_SIZE;
use crate::diagnostic_rendering::ansii::{BOLD, COLOR_BLUE, COLOR_CYAN, COLOR_RED, RESET};
use crate::parse::utils::{AsSpanned, ConvexSpan, intersect_spans};
use crate::source_code::SourceCode;

#[derive(Clone, Copy)]
pub enum AnnotationStyle {
    MainError,
    Context,
}
impl AnnotationStyle {
    pub fn color(self) -> &'static str {
        match self {
            Self::MainError => COLOR_RED,
            Self::Context => COLOR_CYAN,
        }
    }
    pub fn mark_char(self) -> &'static str {
        match self {
            Self::MainError => "^",
            Self::Context => "-",
        }
    }
}

#[derive(Debug)]
pub struct Annotation {
    span: Span,
    source_code: SourceCode,
    message: String,
}

impl Annotation {
    pub fn new(source_code: SourceCode, span: Span, message: String) -> Self {
        Self {
            span,
            source_code,
            message,
        }
    }

    fn write_gutter(f: &mut Formatter, line_num: Option<usize>, gutter_size: usize) -> fmt::Result {
        f.write_str(COLOR_BLUE)?;
        match line_num {
            Some(lnum) => {
                lnum.fmt(f)?;
                for _ in Self::calc_gutter_size(lnum)..gutter_size {
                    f.write_str(" ")?;
                }
            }
            None => {
                for _ in 0..gutter_size {
                    f.write_str(" ")?;
                }
            }
        };

        f.write_fmt(format_args!(" {BOLD}|{RESET} "))?;
        Ok(())
    }

    fn write_span_mark(
        f: &mut Formatter,
        line: Spanned<&str>,
        span: Span,
        message: Arguments<'_>,
        style: AnnotationStyle,
    ) -> fmt::Result {
        let Some(span) = intersect_spans(line.span, span) else {
            return Ok(());
        };

        let leading_whitespace = span.start() - line.span.start();

        let color = style.color();
        f.write_fmt(format_args!("{: <leading_whitespace$}{color}", ""))?;
        for _ in 0..span.len() {
            f.write_str(style.mark_char())?;
        }
        f.write_fmt(format_args!(" {message}{RESET}\n"))?;
        Ok(())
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

    // Returns the range of line and column pairs this span falls into
    fn linecol_range(code: &str, span: Span) -> Range<(usize, usize)> {
        let mut parser = Parser::new(code);
        let mut line_num = 0;
        let mut prev_col_num = None;
        let mut start_linecol = None;
        while !parser.end() {
            let line = parser.take_until_or_end(|c| c == '\n');
            if !parser.end() {
                parser.take_n(1); // take newline char
            }
            if let Some(start_linecol) = start_linecol {
                if !intersect_spans(span, line.span()).is_some() {
                    return start_linecol..(line_num, prev_col_num.unwrap());
                }
            }
            line_num += 1;
            if let Some(intersection) = intersect_spans(span, line.span()) {
                let cur_col_num = intersection.start() - line.span().start() + 1;
                prev_col_num = Some(cur_col_num);
                if start_linecol.is_none() {
                    start_linecol = Some((line_num, cur_col_num));
                }
            }
        }
        if let Some(start_linecol) = start_linecol {
            start_linecol..(line_num, prev_col_num.unwrap())
        } else {
            panic!("Span was out of bounds");
        }
    }

    fn in_window(linenum: usize, span_linenum: usize) -> bool {
        linenum >= span_linenum.saturating_sub(VIEW_SIZE)
            && linenum <= span_linenum.saturating_add(VIEW_SIZE)
    }

    /// Expand a view at the top by 'lines' amount of lines
    /// span: the span of the current view *without the trailing lineending included*
    fn expand_view_top(code: &str, span: Span, lines: usize) -> Span {
        let mut seen_lines = 0;
        for (i, char) in code[..span.start()].char_indices().rev() {
            if char == '\n' {
                seen_lines += 1;
            }

            // Go 1 line to much because we want the start of the line
            if seen_lines == lines + 1 {
                return Span::from(i + 1..span.end()); // +1 so we don't include the newline char
            }
        }
        Span::from(0..span.end())
    }
    /// Expand a view at the bottom by lines amount of lines
    /// span: the span of the current view *without the trailing lineending included*
    fn expand_view_bottom(code: &str, span: Span, lines: usize) -> Span {
        let mut seen_lines = 0;
        for (i, char) in code[span.end()..].char_indices() {
            let i = span.end() + i; // get the real i
            if char == '\n' {
                seen_lines += 1;
            }

            // +1 because the current line already has a \n
            if seen_lines == lines + 1 {
                return Span::from(span.start()..i);
            }
        }
        Span::from(span.start()..code.len())
    }

    fn annotation_view_window(code: &str, span: Span) -> Span {
        Self::expand_view_bottom(
            code,
            Self::expand_view_top(code, span, VIEW_SIZE),
            VIEW_SIZE,
        )
    }

    fn in_view_of_annotations<'a>(
        code: &str,
        line_span: Span,
        annotations: &[(&'a Annotation, AnnotationStyle)],
    ) -> bool {
        for (ann, _) in annotations {
            if intersect_spans(line_span, Self::annotation_view_window(code, ann.span)).is_some() {
                return true;
            };
        }
        false
    }

    fn write_marks_if_needed<'a, 'l>(
        f: &mut Formatter<'_>,
        line: Spanned<&'l str>,
        annotations: &[(&'a Annotation, AnnotationStyle)],
        gutter_size: usize,
    ) -> fmt::Result {
        for (ann, style) in annotations {
            if intersect_spans(ann.span, line.span.clone()).is_some() {
                Self::write_gutter(f, None, gutter_size)?;
                Self::write_span_mark(
                    f,
                    line.clone(),
                    ann.span,
                    format_args!("{}", ann.message),
                    *style,
                )?;
            }
        }
        Ok(())
    }

    fn write_same_source<'a>(
        f: &mut Formatter<'_>,
        annotations: &[(&'a Annotation, AnnotationStyle)],
        gutter_size: Option<usize>,
    ) -> fmt::Result {
        let Some(source) = annotations.first().map(|(a, _)| &a.source_code) else {
            return Ok(());
        };
        let convex = Self::annotation_view_window(
            &source.code,
            annotations
                .iter()
                .map(|(a, _)| a.span)
                .convex_span()
                .unwrap(),
        );

        let gutter_size = gutter_size.unwrap_or_else(|| {
            let (line, _) = Self::linecol_range(&source.code, convex).end;
            Self::calc_gutter_size(line)
        });

        f.write_fmt(format_args!(
            "{COLOR_BLUE}{BOLD}-->{RESET} {}\n",
            source.filename,
        ))?;
        Self::write_gutter(f, None, gutter_size)?;
        f.write_str("\n")?;

        let mut last_dispalyed_line_number = None;
        let mut line_number = 0usize;
        let mut parser = Parser::new(&source.code);
        while !parser.end() {
            let line = parser.take_until_or_end(|c| c == '\n');
            if !parser.end() {
                parser.take_n(1); // Take the newline char
            }

            // If the line is to the right of the convex hull we can early return as an optimization
            // if line.span().end() < convex.start() {
            //     break;
            // }

            line_number += 1;
            if !Self::in_view_of_annotations(&source.code, line.span(), annotations) {
                continue;
            }
            if last_dispalyed_line_number
                .map(|l| l != line_number - 1)
                .unwrap_or(false)
            {
                // we have skipped lines so we need to write ...
                f.write_fmt(format_args!("{COLOR_BLUE}{BOLD}...{RESET}\n"))?;
            }

            last_dispalyed_line_number = Some(line_number);

            Self::write_gutter(f, Some(line_number), gutter_size)?;
            f.write_str(line.str())?;
            f.write_str("\n")?;

            Self::write_marks_if_needed(
                f,
                line.str().spanned(line.span()),
                annotations,
                gutter_size,
            )?;
        }

        Ok(())
    }

    pub fn write_all<'a>(
        f: &mut Formatter<'_>,
        annotations: &[(&'a Annotation, AnnotationStyle)],
    ) -> fmt::Result {
        let mut cur_filename: Option<Rc<str>> = None;
        let mut group_start_index = 0;
        for (i, (an, _)) in annotations.iter().enumerate() {
            if Some(an.source_code.filename.as_ref()) == cur_filename.as_deref() {
                continue;
            } else {
                let group = &annotations[group_start_index..i];
                Self::write_same_source(f, group, None)?;
                cur_filename = Some(an.source_code.filename.clone());
                group_start_index = i;
            }
        }
        let group = &annotations[group_start_index..];
        Self::write_same_source(f, group, None)?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use starryparse::Span;

    use crate::diagnostic_rendering::annotation::Annotation;

    #[test]
    fn linecolnum() {
        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(0..6),
            ),
            (1, 1)..(2, 1),
            "first line at pos 0"
        );

        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(2..10),
            ),
            (1, 3)..(2, 1),
            "first line but not at pos 0"
        );

        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(7..10),
            ),
            (2, 2)..(2, 2),
            "second line"
        )
    }

    #[test]
    fn linecolnum_on_newline() {
        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(4..5),
            ),
            (1, 5)..(1, 5),
            "little bit before"
        );
        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(5..6),
            ),
            (1, 6)..(2, 1),
            "on newline"
        );

        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(5..5),
            ),
            (1, 6)..(1, 6),
            "null span on newline"
        );

        assert_eq!(
            Annotation::linecol_range(
                r#"hello
        world"#,
                Span::from(6..7),
            ),
            (2, 1)..(2, 1),
            "little bit after"
        );
    }
    #[test]
    fn expand_view_top() {
        let code = "line1
line2
line3
line4
line5
";

        assert_eq!(
            Annotation::expand_view_top(code, Span::from(12..17), 1),
            Span::from(6..17)
        )
    }

    #[test]
    fn expand_view_bottom() {
        let code = "line1
line2
line3
line4
line5
";

        assert_eq!(
            Annotation::expand_view_bottom(code, Span::from(12..17), 1),
            Span::from(12..23)
        )
    }
}
