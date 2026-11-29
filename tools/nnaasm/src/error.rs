use crate::{
    diagnostic_rendering::{
        annotation::AnnotationStyle,
        ansii::{BOLD, COLOR_RED, RESET},
    },
    source_code::SourceCode,
};
use starryparse::{Span, Spanned};
use std::fmt::Display;

use crate::diagnostic_rendering::annotation::Annotation;

#[derive(Debug)]
pub struct AsmError {
    pub main_error: Annotation,
    pub context: Vec<Annotation>,
}
impl AsmError {
    const VIEW_SIZE: usize = 2;

    pub fn new(source_code: SourceCode, span: Span, message: String) -> Self {
        Self {
            main_error: Annotation::new(source_code, span, message),
            context: Vec::new(),
        }
    }
    pub fn add_context_annotation(&mut self, ann: Annotation) {
        self.context.push(ann);
    }
}
impl Display for AsmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{COLOR_RED}{BOLD}error:{RESET}\n",))?;

        let styled_annotations: Vec<(&Annotation, AnnotationStyle)> =
            [(&self.main_error, AnnotationStyle::MainError)]
                .into_iter()
                .chain(
                    self.context
                        .iter()
                        .map(|ann| (ann, AnnotationStyle::Context)),
                )
                .collect();

        Annotation::write_all(f, &styled_annotations)?;
        Ok(())
    }
}
pub trait IntoAsmError {
    fn into_asm_error(self, source_code: SourceCode) -> AsmError;
}

impl IntoAsmError for Spanned<std::io::Error> {
    fn into_asm_error<'a>(self, source_code: SourceCode) -> AsmError {
        let message = match self.inner.kind() {
            std::io::ErrorKind::NotFound => "File not found".to_string(),
            _ => {
                format!("io error: {}", self.inner)
            }
        };
        AsmError::new(source_code, self.span, message)
    }
}

#[cfg(test)]
mod test {
    use crate::diagnostic_rendering::annotation::Annotation;
    use crate::diagnostic_rendering::ansii::{BOLD, COLOR_BLUE, COLOR_CYAN, COLOR_RED, RESET};
    use crate::error::AsmError;
    use crate::source_code::SourceCode;
    use starryparse::Span;

    fn code() -> SourceCode {
        let code = "prev line
test I am wrong something
test2
test3
test4
test5
test6
test7
test8
test9
test10
";
        SourceCode::new("test".into(), code.into())
    }

    fn assert_basic_error(code: SourceCode, span: impl Into<Span>, expected: impl Into<String>) {
        let err = AsmError::new(code, span.into(), "wrong".into());

        assert_error(err, expected);
    }

    fn assert_error(err: AsmError, expected: impl Into<String>) {
        let expected = expected.into();
        println!("Expect:\n{}", &expected);
        println!("Got:\n{}", &err);

        let expected_no_esc = expected.replace("\x1b", "<ESC>");
        let got_no_esc = expected.replace("\x1b", "<ESC>");

        println!("Expect:\n{}", &expected_no_esc);
        println!("Got:\n{}", &got_no_esc);

        assert_eq!(err.to_string(), expected);
    }

    #[test]
    fn display() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}1 {BOLD}|{RESET} prev line
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}  {BOLD}|{RESET}      {COLOR_RED}^^^^^^^^^^ wrong{RESET}
{COLOR_BLUE}3 {BOLD}|{RESET} test2
"
        );
        assert_basic_error(code(), 15..25, expect);
    }

    #[test]
    fn multiline() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}1 {BOLD}|{RESET} prev line
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}  {BOLD}|{RESET}      {COLOR_RED}^^^^^^^^^^^^^^^^^^^^ wrong{RESET}
{COLOR_BLUE}3 {BOLD}|{RESET} test2
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_RED}^^^^^ wrong{RESET}
{COLOR_BLUE}4 {BOLD}|{RESET} test3
"
        );
        assert_basic_error(code(), 15..41, expect);
    }

    #[test]
    fn display_first_char_of_newline() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}1 {BOLD}|{RESET} prev line
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_RED}^^^ wrong{RESET}
{COLOR_BLUE}3 {BOLD}|{RESET} test2
"
        );
        assert_basic_error(code(), 10..13, expect);
    }

    #[test]
    fn context_annotation_same_file_expanded_view() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}1 {BOLD}|{RESET} prev line
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_CYAN}--- because of this{RESET}
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_RED}^^^ wrong{RESET}
{COLOR_BLUE}3 {BOLD}|{RESET} test2
"
        );

        let source_code = code();
        let mut err = AsmError::new(source_code.clone(), Span::from(10..13), "wrong".into());
        err.add_context_annotation(Annotation::new(
            source_code,
            Span::from(0..3),
            "because of this".into(),
        ));
        assert_error(err, expect);
    }

    #[test]
    fn context_annotation_same_file_same_view() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}3 {BOLD}|{RESET} test2
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_RED}^^^^^ test2{RESET}
{COLOR_BLUE}4 {BOLD}|{RESET} test3
{COLOR_BLUE}5 {BOLD}|{RESET} test4
{COLOR_BLUE}6 {BOLD}|{RESET} test5
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_CYAN}----- test5{RESET}
{COLOR_BLUE}7 {BOLD}|{RESET} test6
"
        );
        let source_code = code();
        let mut err = AsmError::new(source_code.clone(), Span::from(36..41), "test2".into());
        err.add_context_annotation(Annotation::new(
            source_code,
            Span::from(54..59),
            "test5".into(),
        ));
        assert_error(err, expect);
    }

    #[test]
    fn context_annotation_same_file_different_view() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}  {BOLD}|{RESET} 
{COLOR_BLUE}1 {BOLD}|{RESET} prev line
{COLOR_BLUE}2 {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_RED}^^^^ test{RESET}
{COLOR_BLUE}3 {BOLD}|{RESET} test2
{COLOR_BLUE}{BOLD}...{RESET}
{COLOR_BLUE}6 {BOLD}|{RESET} test5
{COLOR_BLUE}7 {BOLD}|{RESET} test6
{COLOR_BLUE}  {BOLD}|{RESET} {COLOR_CYAN}----- test6{RESET}
{COLOR_BLUE}8 {BOLD}|{RESET} test7
"
        );
        let source_code = code();
        let mut err = AsmError::new(source_code.clone(), Span::from(10..14), "test".into());
        err.add_context_annotation(Annotation::new(
            source_code,
            Span::from(60..65),
            "test6".into(),
        ));
        assert_error(err, expect);
    }

    #[test]
    fn gutter_size_increase_on_second_annotation() {
        let expect = format!(
            "{COLOR_RED}{BOLD}error:{RESET}
{COLOR_BLUE}{BOLD}-->{RESET} test
{COLOR_BLUE}   {BOLD}|{RESET} 
{COLOR_BLUE}1  {BOLD}|{RESET} prev line
{COLOR_BLUE}   {BOLD}|{RESET} {COLOR_RED}^^^ start{RESET}
{COLOR_BLUE}2  {BOLD}|{RESET} test I am wrong something
{COLOR_BLUE}{BOLD}...{RESET}
{COLOR_BLUE}9  {BOLD}|{RESET} test8
{COLOR_BLUE}10 {BOLD}|{RESET} test9
{COLOR_BLUE}   {BOLD}|{RESET} {COLOR_CYAN}----- test9{RESET}
{COLOR_BLUE}11 {BOLD}|{RESET} test10
"
        );
        let source_code = code();
        let mut err = AsmError::new(source_code.clone(), Span::from(0..3), "start".into());
        err.add_context_annotation(Annotation::new(
            source_code,
            Span::from(78..83),
            "test9".into(),
        ));
        assert_error(err, expect);
    }
}
