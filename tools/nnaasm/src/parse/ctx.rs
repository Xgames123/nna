use libnna::isa::Architecture;

pub struct ParseContext {
    pub(super) current_arch: Architecture,
}
impl ParseContext {
    pub fn new(arch: Architecture) -> ParseContext {
        Self { current_arch: arch }
    }
}
