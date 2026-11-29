use crate::{
    diagnostic_rendering::annotation::Annotation,
    error::{AsmError, IntoAsmError},
    machinecode::org::Org,
    source_code::SourceCode,
};
use starryparse::Spanned;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MachineCodeError {
    #[error(
        "Everything needs to be defined inside an .org statement. Otherwise the assembler can't know where to put it in the final output binary"
    )]
    NoOrg,
    #[error("This org ({0}) overlaps with: {other_org}", other_org=.1.inner)]
    OrgOverlap(Org, Spanned<Org>),
    #[error("This org (size: {0:#04x}) extends past the bounds of the bank it is in.")]
    OrgOutOfBounds(usize),
    #[error("label '{0}' is not defined")]
    LabelNotDefined(Box<str>),
    #[error("Address is not reachable from here.")]
    ReachableAssertionFailed,
}

impl IntoAsmError for Spanned<MachineCodeError> {
    fn into_asm_error(self, source_code: SourceCode) -> AsmError {
        let mut err = AsmError::new(source_code.clone(), self.span, self.to_string());
        match &self.inner {
            MachineCodeError::OrgOverlap(_, other) => err.add_context_annotation(Annotation::new(
                source_code,
                other.span,
                "Overlapped by this org".to_string(),
            )),
            _ => {}
        }

        err
    }
}
