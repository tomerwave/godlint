use crate::{
    rules::Languages,
    source::{Dialect, Language, TextFile, Workflow},
};

pub(super) fn dialect_of(file: &TextFile) -> Option<Dialect> {
    if file.path() == std::path::Path::new("<branch>") {
        return Some(Dialect::Repository);
    }
    if Workflow::names(file.path()) {
        return Some(Dialect::Workflow);
    }
    Language::from_path(file.path()).map(Language::dialect)
}

pub(super) fn supports(languages: Languages, file: &TextFile) -> bool {
    dialect_of(file).is_none_or(|dialect| languages.analyses(dialect))
}
