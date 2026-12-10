use crate::{
    analyzers::SourceFacts,
    config::{
        Config, RestrictedCall as RestrictedCallConfiguration, RestrictedCallRule, Scope, Severity,
    },
    facts::CallFact,
    rules::{
        CallRule, Finding, Rule, Violation,
        catalogue::{Catalogue, spelled},
        evaluate_call_rule, when_configured,
    },
    source::Dialect,
};

const BUILT_INS: Catalogue = Catalogue(&[
    ("process.exit", Dialect::JavaScript),
    ("sys.exit", Dialect::Python),
    ("os._exit", Dialect::Python),
    ("std::process::exit", Dialect::Rust),
    ("os.Exit", Dialect::Go),
]);

pub struct RestrictedCall;

impl Rule for RestrictedCall {
    const ID: &'static str = "architecture/restricted-call";

    type Configuration = RestrictedCallRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl CallRule for RestrictedCall {
    fn check(call: &CallFact, configuration: &Self::Configuration) -> Option<Violation> {
        let name = spelled(call);
        let configured = configuration
            .calls
            .iter()
            .find(|restriction| restriction.name == name);

        is_restricted(call, &name, configured).then(|| Violation::RestrictedCall {
            callee: name,
            reason: configured.and_then(|restriction| restriction.reason.clone()),
        })
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.restricted_call.as_ref(), |rule| {
        evaluate_call_rule::<RestrictedCall>(facts, rule)
    })
}

fn is_restricted(
    call: &CallFact,
    name: &str,
    configured: Option<&RestrictedCallConfiguration>,
) -> bool {
    let restricted = if BUILT_INS.lists(name) {
        BUILT_INS.speaks(call.source().language(), name)
    } else {
        configured.is_some()
    };

    restricted && configured.is_none_or(|restriction| reaches(call, restriction))
}

fn reaches(call: &CallFact, restriction: &RestrictedCallConfiguration) -> bool {
    let shape = !restriction.without_arguments || call.argument_count() == 0;

    shape && Scope::of(restriction).covers(call.source().path_text())
}
