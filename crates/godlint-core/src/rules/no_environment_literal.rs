use crate::{
    analyzers::SourceFacts,
    config::{Config, NoEnvironmentLiteralRule, Severity},
    rules::{
        Absence, Finding, Languages, Reporting, Rule, Violation, lexical, report, when_configured,
    },
    source::Dialect,
};

pub struct NoEnvironmentLiteral;

impl Rule for NoEnvironmentLiteral {
    const ID: &'static str = "architecture/no-environment-literal";
    const LANGUAGES: Languages =
        Languages::all_but(&[(Dialect::Workflow, Absence::NoSuchConstruct)]);
    type Configuration = NoEnvironmentLiteralRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_environment_literal.as_ref(), |rule| {
        let reporting = Reporting::of::<NoEnvironmentLiteral>(rule);
        facts
            .iter()
            .flat_map(|facts| evaluate_file(facts, &rule.names, reporting))
            .collect()
    })
}

fn evaluate_file(facts: &SourceFacts, names: &[String], reporting: Reporting<'_>) -> Vec<Finding> {
    let code = lexical::code_text(facts);
    report(
        reporting,
        lexical::code_literals(&code)
            .into_iter()
            .filter_map(|(range, value)| {
                let name = names.iter().find(|name| names_environment(&value, name))?;
                let violation = Violation::EnvironmentLiteral {
                    value,
                    name: name.clone(),
                };
                Some((facts.source().text_file(), range, violation))
            }),
    )
}

fn names_environment(value: &str, name: &str) -> bool {
    let value = value.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    value.match_indices(&name).any(|(start, _)| {
        let before = value[..start].chars().next_back();
        let after = value[start + name.len()..].chars().next();
        before.is_none_or(is_separator) && after.is_none_or(is_separator)
    })
}

fn is_separator(character: char) -> bool {
    matches!(character, '.' | '-' | '_' | '/' | ':')
}
