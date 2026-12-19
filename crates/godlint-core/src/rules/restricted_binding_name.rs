use crate::{
    analyzers::SourceFacts,
    config::{Config, RestrictedBindingNameRule, Severity},
    rules::{Absence, Finding, Languages, Reporting, Rule, Violation, report, when_configured},
    source::Dialect,
};

pub struct RestrictedBindingName;

impl Rule for RestrictedBindingName {
    const ID: &'static str = "style/restricted-binding-name";
    const LANGUAGES: Languages = Languages::all_but(&[
        (Dialect::Go, Absence::NotImplemented),
        (Dialect::Python, Absence::NotImplemented),
        (Dialect::Rust, Absence::NotImplemented),
        (Dialect::Workflow, Absence::NoSuchConstruct),
    ]);

    type Configuration = RestrictedBindingNameRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.restricted_binding_name.as_ref(), |rule| {
        report(
            Reporting::of::<RestrictedBindingName>(rule),
            facts.iter().flat_map(|source| {
                let file = source.source().text_file();
                source.binding_names().iter().filter_map(move |&range| {
                    let name = file.slice(range);
                    let matched = rule.names.iter().find(|candidate| *candidate == name)?;
                    let violation = Violation::RestrictedBindingName {
                        name: matched.clone(),
                    };
                    Some((file, range, violation))
                })
            }),
        )
    })
}
