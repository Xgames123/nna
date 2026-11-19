use crate::{
    error::{AsmError, IntoAsmError},
    machinecode::org::Org,
};
use starryparse::Spanned;
use std::rc::Rc;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MachineCodeError {
    #[error("Everything needs to be defined inside an .org statement. Otherwise the assembler can't know where to put it in the final output binary")]
    NoOrg,
    #[error("This org ({0}) overlaps with: {1}")]
    OrgOverlap(Org, Org),
    #[error("This org (size: {0:#04x}) extends past the bounds of the bank it is in.")]
    OrgOutOfBounds(usize),
    #[error("label '{0}' is not defined")]
    LabelNotDefined(Box<str>),
    #[error("Address is not reachable from here.")]
    ReachableAssertionFailed,
}

impl IntoAsmError for Spanned<MachineCodeError> {
    fn into_asm_error<'a>(self, code: &'a str, filename: Rc<str>) -> AsmError<'a> {
        let message = self.to_string();
        AsmError {
            filename,
            code,
            message,
            span: self.span,
        }
    }
}
