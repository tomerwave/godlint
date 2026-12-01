use crate::{
    config::{Config, NoShellcheckDisableRule, Severity},
    repository::RepositoryFacts,
    rules::{Finding, Languages, Rule, Violation, lines::evaluate_lines, when_configured},
};

pub struct NoShellcheckDisable;

impl Rule for NoShellcheckDisable {
    const ID: &'static str = "repository/no-shellcheck-disable";

    const LANGUAGES: Languages = Languages::REPOSITORY;

    type Configuration = NoShellcheckDisableRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(repository: &RepositoryFacts, config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_shellcheck_disable.as_ref(), |rule| {
        evaluate_lines::<NoShellcheckDisable>(
            repository.scripts_and_yaml(),
            rule,
            disables_shellcheck,
        )
    })
}

pub(crate) fn disables_shellcheck(line: &str) -> Option<Violation> {
    let comment = line.trim_start().strip_prefix('#')?.trim_start();
    let directive = comment.strip_prefix("shellcheck ")?;

    directive
        .split_whitespace()
        .any(|setting| setting.starts_with("disable="))
        .then_some(Violation::ShellcheckDisabled)
}
