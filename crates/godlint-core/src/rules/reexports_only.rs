use crate::{
    analyzers::SourceFacts,
    config::{Config, ReexportsOnlyRule, Severity},
    rules::{Absence, Finding, Languages, Reporting, Rule, Violation, report, when_configured},
    source::Dialect,
};

pub struct ReexportsOnly;

impl Rule for ReexportsOnly {
    const ID: &'static str = "architecture/reexports-only";
    const LANGUAGES: Languages = Languages::all_but(&[
        (Dialect::Go, Absence::NoSuchConstruct),
        (Dialect::Python, Absence::NotImplemented),
        (Dialect::Rust, Absence::NotImplemented),
        (Dialect::Workflow, Absence::NoSuchConstruct),
    ]);

    type Configuration = ReexportsOnlyRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.reexports_only.as_ref(), |rule| {
        report(
            Reporting::of::<ReexportsOnly>(rule),
            facts
                .iter()
                .filter(|source| {
                    crate::rules::catalogue::matches(source.source(), &rule.entry_points)
                })
                .filter_map(|source| {
                    let range = source.first_local_statement()?;
                    Some((
                        source.source().text_file(),
                        range,
                        Violation::LocalStatement,
                    ))
                }),
        )
    })
}
