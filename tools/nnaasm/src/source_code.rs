use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct SourceCode {
    pub filename: Rc<str>,
    pub code: Rc<str>,
}

impl SourceCode {
    pub fn new(filename: Rc<str>, code: Rc<str>) -> Self {
        Self { filename, code }
    }
}
