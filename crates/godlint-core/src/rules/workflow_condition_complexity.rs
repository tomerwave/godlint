use crate::{
    analyzers::workflow::WorkflowFacts,
    config::{Config, Severity, WorkflowConditionComplexityRule},
    facts::workflow::unbraced,
    rules::{
        Finding, Languages, Rule, Violation, WorkflowRule, evaluate_workflow_rule, when_configured,
    },
    source::SourceRange,
};

const MAX_LOGICAL_OPERATORS: usize = 2;

const LOGICAL_OPERATORS: [&str; 2] = ["&&", "||"];

pub struct WorkflowConditionComplexity;

impl Rule for WorkflowConditionComplexity {
    const ID: &'static str = "ci/condition-complexity";

    const LANGUAGES: Languages = Languages::WORKFLOWS;

    type Configuration = WorkflowConditionComplexityRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl WorkflowRule for WorkflowConditionComplexity {
    fn check(
        workflow: &WorkflowFacts,
        _configuration: &Self::Configuration,
    ) -> Vec<(SourceRange, Violation)> {
        let step_conditions = workflow.steps().iter().filter_map(|step| step.condition());
        let job_conditions = workflow.jobs().iter().filter_map(|job| job.condition());

        step_conditions
            .chain(job_conditions)
            .filter(|condition| is_complex(workflow.file().slice(*condition)))
            .map(|condition| {
                let expression = unbraced(workflow.file().slice(condition).trim()).to_owned();

                (
                    condition,
                    Violation::ComplexWorkflowCondition { expression },
                )
            })
            .collect()
    }
}

pub fn evaluate(workflows: &[WorkflowFacts], config: &Config) -> Vec<Finding> {
    when_configured(
        config.rules.workflow_condition_complexity.as_ref(),
        |rule| evaluate_workflow_rule::<WorkflowConditionComplexity>(workflows, rule),
    )
}

fn is_complex(condition: &str) -> bool {
    let logic = without_strings(condition);
    let operators: usize = LOGICAL_OPERATORS
        .iter()
        .map(|operator| logic.matches(operator).count())
        .sum();

    operators > MAX_LOGICAL_OPERATORS || logic.to_ascii_lowercase().contains("fromjson(")
}

fn without_strings(condition: &str) -> String {
    condition.split('\'').step_by(2).collect()
}
