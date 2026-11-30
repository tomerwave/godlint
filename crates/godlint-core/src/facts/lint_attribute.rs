use crate::source::{SourceFile, SourceRange};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LintAttributeFact {
    source: SourceFile,
    range: SourceRange,
}

impl LintAttributeFact {
    pub fn new(source: SourceFile, range: SourceRange) -> Self {
        Self { source, range }
    }

    pub fn source(&self) -> &SourceFile {
        &self.source
    }

    pub fn range(&self) -> SourceRange {
        self.range
    }

    pub fn level(&self) -> &str {
        &self.source.source()[self.range.start()..self.range.end()]
    }
}
