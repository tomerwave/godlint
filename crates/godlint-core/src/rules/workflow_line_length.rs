use crate::{
    analyzers::workflow::WorkflowFacts,
    config::{Config, LineLengthRule, Severity},
    rules::{
        Finding, Languages, Rule, line_length::long_line, lines::evaluate_lines, when_configured,
    },
};

pub struct WorkflowLineLength;

impl Rule for WorkflowLineLength {
    const ID: &'static str = "ci/line-length";

    const LANGUAGES: Languages = Languages::WORKFLOWS;

    type Configuration = LineLengthRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(workflows: &[WorkflowFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.workflow_line_length.as_ref(), |rule| {
        let files = workflows.iter().map(WorkflowFacts::file);

        evaluate_lines::<WorkflowLineLength>(files, rule, long_line)
    })
}
