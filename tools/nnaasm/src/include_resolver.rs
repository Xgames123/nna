use std::{fs::File, io::Read, rc::Rc};

use starryparse::{Span, Spanned};

use crate::{
    error::AsmError,
    parse::{item::Item, source_code::SourceCode},
};

pub fn resolve_includes<'a>(
    source_code: &mut SourceCode,
    code: &'a str,
    filename: Rc<str>,
) -> Result<(), AsmError<'a>> {
    for token in source_code.iter_items_mut() {
        match &token.inner {
            Item::IncludeBytes(path) => {
                let mut file = File::open(path)
                    .map_err(|e| io_to_asm_err(e, token.span.clone(), code, filename.clone()))?;
                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer)
                    .map_err(|e| io_to_asm_err(e, token.span.clone(), code, filename.clone()))?;
                let _ =
                    std::mem::replace(token, Spanned::new(Item::Bytes(buffer), token.span.clone()));
            }
            _ => {}
        }
    }
    Ok(())
}

fn io_to_asm_err<'a>(
    io: std::io::Error,
    span: Span,
    code: &'a str,
    filename: Rc<str>,
) -> AsmError<'a> {
    let message = match io.kind() {
        std::io::ErrorKind::NotFound => "File not found".to_string(),
        _ => {
            format!("io error: {}", io)
        }
    };
    AsmError {
        filename,
        code,
        span,
        message,
    }
}
