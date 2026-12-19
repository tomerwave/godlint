use crate::{
    analyzers::SourceFacts,
    config::{Config, NoProductionLogRule, Severity},
    facts::FunctionFact,
    rules::{
        Absence, Finding, FunctionRule, Languages, Rule, Violation, evaluate_function_rule,
        when_configured,
    },
    source::Dialect,
};

pub struct SilentRejection;

impl Rule for SilentRejection {
    const ID: &'static str = "reliability/silent-rejection";
    const LANGUAGES: Languages = Languages::all_but(&[
        (Dialect::Python, Absence::NoSuchConstruct),
        (Dialect::Go, Absence::NoSuchConstruct),
        (Dialect::Rust, Absence::NoSuchConstruct),
        (Dialect::Workflow, Absence::NoSuchConstruct),
    ]);
    type Configuration = NoProductionLogRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl FunctionRule for SilentRejection {
    fn check(
        function: &FunctionFact,
        _facts: &SourceFacts,
        _configuration: &Self::Configuration,
    ) -> Option<Violation> {
        function
            .silent_rejection
            .then_some(Violation::SilentRejection)
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.silent_rejection.as_ref(), |rule| {
        evaluate_function_rule::<SilentRejection>(facts, rule)
    })
}
