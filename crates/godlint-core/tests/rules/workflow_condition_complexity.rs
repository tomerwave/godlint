use std::path::PathBuf;

use godlint_core::{
    analyzers::workflow::{self, WorkflowFacts},
    config::{Severity, WorkflowConditionComplexityRule},
    rules::{
        Violation, evaluate_workflow_rule,
        workflow_condition_complexity::WorkflowConditionComplexity,
    },
    source::TextFile,
};

fn workflow(body: &str) -> WorkflowFacts {
    let file = TextFile::new(PathBuf::from(".github/workflows/ci.yml"), body.into())
        .unwrap_or_else(|error| panic!("creates workflow: {error}"));

    workflow::read(&file).unwrap_or_else(|error| panic!("reads workflow: {error}"))
}

fn reported(body: &str) -> Vec<String> {
    let facts = workflow(body);
    let configuration = WorkflowConditionComplexityRule {
        severity: Severity::Error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
    };

    evaluate_workflow_rule::<WorkflowConditionComplexity>(
        std::slice::from_ref(&facts),
        &configuration,
    )
    .into_iter()
    .map(|finding| match finding.violation {
        Violation::ComplexWorkflowCondition { expression } => expression,
        other => panic!("unexpected violation: {other:?}"),
    })
    .collect()
}

fn step_condition(condition: &str) -> String {
    format!(
        "jobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - if: {condition}\n        run: x\n"
    )
}

fn job_condition(condition: &str) -> String {
    format!(
        "jobs:\n  build:\n    if: {condition}\n    runs-on: ubuntu-latest\n    steps:\n      - run: x\n"
    )
}

#[test]
fn three_logical_operators_in_a_step_condition_are_reported() {
    let condition = "a == 'x' && b == 'y' || c == 'z' && d";

    assert_eq!(reported(&step_condition(condition)), vec![condition]);
}

#[test]
fn three_logical_operators_in_a_job_condition_are_reported() {
    let condition = "a || b || c || d";

    assert_eq!(reported(&job_condition(condition)), vec![condition]);
}

#[test]
fn two_logical_operators_are_allowed() {
    assert!(reported(&step_condition("a && b || c")).is_empty());
}

#[test]
fn a_braced_condition_is_reported_without_its_braces() {
    let body = step_condition("${{ a && b && c && d }}");

    assert_eq!(reported(&body), vec!["a && b && c && d"]);
}

#[test]
fn from_json_is_reported_whatever_its_case() {
    for condition in [
        "fromJSON(vars.ENABLED)",
        "fromjson(vars.ENABLED)",
        "FromJson(x).y",
    ] {
        assert_eq!(reported(&step_condition(condition)), vec![condition]);
    }
}

#[test]
fn operators_and_from_json_inside_a_string_are_not_counted() {
    let condition = "github.event.head_commit.message != 'a && b || c && fromJSON(d)'";

    assert!(reported(&step_condition(condition)).is_empty());
}

#[test]
fn an_escaped_quote_does_not_hide_a_later_operator() {
    let condition = "a == 'it''s' && b && c && d";

    assert_eq!(reported(&step_condition(condition)), vec![condition]);
}

#[test]
fn a_step_without_a_condition_is_not_reported() {
    let body = "jobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: x\n";

    assert!(reported(body).is_empty());
}
