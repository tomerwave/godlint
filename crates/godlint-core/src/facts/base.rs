use crate::source::TextFile;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BaseFileFact {
    base: TextFile,
    current: Option<TextFile>,
}

impl BaseFileFact {
    pub fn new(base: TextFile, current: Option<TextFile>) -> Self {
        Self { base, current }
    }

    pub fn base(&self) -> &TextFile {
        &self.base
    }

    pub fn current(&self) -> Option<&TextFile> {
        self.current.as_ref()
    }
}
