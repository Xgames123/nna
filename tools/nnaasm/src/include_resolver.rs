use std::{fs::File, io::Read};

use starryparse::Spanned;

use crate::{
    error::{AsmError, IntoAsmError},
    parse::{item::Item, source_code::CodeModule, utils::AsSpanned},
    source_code::SourceCode,
};

pub fn resolve_includes(module: &mut CodeModule, source_code: SourceCode) -> Result<(), AsmError> {
    for token in module.iter_items_mut() {
        match &token.inner {
            Item::IncludeBytes(path) => {
                let mut file = File::open(path).map_err(|e| {
                    e.spanned(token.span.clone())
                        .into_asm_error(source_code.clone())
                })?;
                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer).map_err(|e| {
                    e.spanned(token.span.clone())
                        .into_asm_error(source_code.clone())
                })?;
                let _ =
                    std::mem::replace(token, Spanned::new(Item::Bytes(buffer), token.span.clone()));
            }
            _ => {}
        }
    }
    Ok(())
}
