use crate::{
    analyzers::SourceFacts,
    config::{BooleanArgumentsRule, Config, Severity},
    facts::{CallArgument, CallFact},
    rules::{CallRule, Finding, Rule, Violation, evaluate_call_rule, when_configured},
};

const MAX_BOOLEAN_ARGUMENTS: usize = 1;

pub struct BooleanArguments;

impl Rule for BooleanArguments {
    const ID: &'static str = "maintainability/boolean-arguments";

    type Configuration = BooleanArgumentsRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl CallRule for BooleanArguments {
    fn check(call: &CallFact, _configuration: &Self::Configuration) -> Option<Violation> {
        if call.is_macro() {
            return None;
        }

        let booleans = call
            .arguments()
            .iter()
            .filter(|argument| is_bare_boolean(argument))
            .count();

        (booleans > MAX_BOOLEAN_ARGUMENTS).then(|| Violation::BooleanArguments {
            callee: call.callee().to_owned(),
            count: booleans,
        })
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.boolean_arguments.as_ref(), |rule| {
        evaluate_call_rule::<BooleanArguments>(facts, rule)
    })
}

fn is_bare_boolean(argument: &CallArgument) -> bool {
    argument.is_boolean && argument.name.is_none()
}
