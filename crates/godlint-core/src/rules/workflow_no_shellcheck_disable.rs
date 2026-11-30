use crate::{
    analyzers::workflow::WorkflowFacts,
    config::{Config, NoShellcheckDisableRule, Severity},
    rules::{
        Finding, Languages, Rule, lines::evaluate_lines,
        no_shellcheck_disable::disables_shellcheck, when_configured,
    },
};

pub struct WorkflowNoShellcheckDisable;

impl Rule for WorkflowNoShellcheckDisable {
    const ID: &'static str = "ci/no-shellcheck-disable";

    const LANGUAGES: Languages = Languages::WORKFLOWS;

    type Configuration = NoShellcheckDisableRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(workflows: &[WorkflowFacts], config: &Config) -> Vec<Finding> {
    when_configured(
        config.rules.workflow_no_shellcheck_disable.as_ref(),
        |rule| {
            let files = workflows.iter().map(WorkflowFacts::file);

            evaluate_lines::<WorkflowNoShellcheckDisable>(files, rule, disables_shellcheck)
        },
    )
}
