use std::path::PathBuf;

use godlint_core::{
    analyzers::workflow,
    rules::{Rule, Violation, workflow_no_shellcheck_disable},
    source::TextFile,
};

use super::support::config;

const ENABLED: &str = "version: 1\nrules:\n  ci/no-shellcheck-disable:\n    severity: error\n";

fn reported(body: &str) -> Vec<(usize, Violation)> {
    let file = TextFile::new(PathBuf::from(".github/workflows/ci.yml"), body.to_owned())
        .unwrap_or_else(|error| panic!("creates workflow: {error}"));
    let facts = workflow::read(&file).unwrap_or_else(|error| panic!("reads workflow: {error}"));

    workflow_no_shellcheck_disable::evaluate(std::slice::from_ref(&facts), &config(ENABLED))
        .into_iter()
        .map(|finding| (finding.line, finding.violation))
        .collect()
}

#[test]
fn a_disable_directive_in_a_run_script_is_reported() {
    assert_eq!(
        workflow_no_shellcheck_disable::WorkflowNoShellcheckDisable::ID,
        "ci/no-shellcheck-disable"
    );
    let body = concat!(
        "jobs:\n",
        "  build:\n",
        "    runs-on: ubuntu-latest\n",
        "    steps:\n",
        "      - run: |\n",
        "          # shellcheck disable=SC2086\n",
        "          deploy $TARGETS\n",
    );

    assert_eq!(reported(body), vec![(6, Violation::ShellcheckDisabled)]);
}

#[test]
fn a_script_without_a_directive_is_not_reported() {
    let body = concat!(
        "jobs:\n",
        "  build:\n",
        "    runs-on: ubuntu-latest\n",
        "    steps:\n",
        "      - run: deploy \"$TARGET\"\n",
    );

    assert!(reported(body).is_empty());
}
