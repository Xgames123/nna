pub mod ctx;
pub mod error;
pub mod instruction;
pub mod item;
pub mod source_code;
pub mod token;
pub mod utils;
pub mod value;

#[cfg(test)]
mod test {
    use libnna::isa::Architecture;
    use starryparse::{Span, Spanned};

    use crate::{
        error::IntoAsmError,
        parse::{ctx::ParseContext, error::ParseError, source_code::CodeModule},
        source_code::SourceCode,
    };

    #[test]
    fn test() {
        let code = r#"
.arch "nna8v2"
.org 0x00
; i am comment
i_am_invalid
mov r1 r1
; some stuff
        "#;

        let r = CodeModule::parse_from_str(code, &mut ParseContext::new(Architecture::Nna8v1));

        dbg!(&code[41..53]);
        match r.as_ref() {
            Err(e) => {
                eprintln!(
                    "{}",
                    e.clone()
                        .into_asm_error(SourceCode::new("test".into(), code.into()))
                )
            }
            _ => {}
        };

        assert_eq!(
            r,
            Err(Spanned::new(
                ParseError::UnknownInstruction,
                Span::from(41..53)
            ))
        );
    }
}
