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
    let breakable = !is_one_unbreakable_value(line);

    (length > MAX_LINE_LENGTH && breakable).then_some(Violation::LongLine { length })
}

fn is_one_unbreakable_value(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let value = without_version_comment(without_key(without_list_dash(&words)));

    value.len() == 1
}

fn without_list_dash<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["-", rest @ ..] => rest,
        _ => words,
    }
}

fn without_key<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        [key, value @ ..] if key.ends_with(':') && !value.is_empty() => value,
        _ => words,
    }
}

fn without_version_comment<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        [value @ .., "#", _] => value,
        _ => words,
    }
}
