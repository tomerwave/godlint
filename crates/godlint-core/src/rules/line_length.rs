use crate::{
    config::{Config, LineLengthRule, Severity},
    repository::RepositoryFacts,
    rules::{Finding, Languages, Rule, Violation, lines::evaluate_lines, when_configured},
};

const MAX_LINE_LENGTH: usize = 100;

pub struct LineLength;

impl Rule for LineLength {
    const ID: &'static str = "repository/line-length";

    const LANGUAGES: Languages = Languages::REPOSITORY;

    type Configuration = LineLengthRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(repository: &RepositoryFacts, config: &Config) -> Vec<Finding> {
    when_configured(config.rules.line_length.as_ref(), |rule| {
        evaluate_lines::<LineLength>(repository.scripts_and_yaml(), rule, long_line)
    })
}

pub(crate) fn long_line(line: &str) -> Option<Violation> {
    let length = line.chars().count();

    (length > MAX_LINE_LENGTH).then_some(Violation::LongLine { length })
}
