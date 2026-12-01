use std::path::PathBuf;

use godlint_core::{
    analyzers::workflow,
    rules::{Rule, Violation, workflow_line_length},
    source::TextFile,
};

use super::support::config;

const ENABLED: &str = "version: 1\nrules:\n  ci/line-length:\n    severity: error\n";

fn reported(body: &str) -> Vec<(usize, Violation)> {
    let file = TextFile::new(PathBuf::from(".github/workflows/ci.yml"), body.to_owned())
        .unwrap_or_else(|error| panic!("creates workflow: {error}"));
    let facts = workflow::read(&file).unwrap_or_else(|error| panic!("reads workflow: {error}"));

    workflow_line_length::evaluate(std::slice::from_ref(&facts), &config(ENABLED))
        .into_iter()
        .map(|finding| (finding.line, finding.violation))
        .collect()
}

fn workflow_running(script: &str) -> String {
    format!("jobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: {script}\n")
}

#[test]
fn a_long_workflow_line_is_reported() {
    assert_eq!(
        workflow_line_length::WorkflowLineLength::ID,
        "ci/line-length"
    );
    let script = "make ".repeat(19);

    assert_eq!(
        reported(&workflow_running(&script)),
        vec![(5, Violation::LongLine { length: 108 })]
    );
}

#[test]
fn a_short_workflow_is_not_reported() {
    assert!(reported(&workflow_running("make test")).is_empty());
}
