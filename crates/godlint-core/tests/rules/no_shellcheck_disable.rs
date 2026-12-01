use std::path::PathBuf;

use godlint_core::{
    repository::RepositoryFacts,
    rules::{Rule, no_shellcheck_disable},
    source::TextFile,
};

use super::support::config;

const ENABLED: &str =
    "version: 1\nrules:\n  repository/no-shellcheck-disable:\n    severity: error\n";

fn reported_lines(script: &str) -> Vec<usize> {
    let file = TextFile::new(PathBuf::from("deploy.sh"), script.to_owned())
        .unwrap_or_else(|error| panic!("creates script: {error}"));
    let repository = RepositoryFacts::new(None).with_scripts_and_yaml(vec![file]);

    no_shellcheck_disable::evaluate(&repository, &config(ENABLED))
        .into_iter()
        .map(|finding| finding.line)
        .collect()
}

#[test]
fn a_disable_directive_is_reported() {
    assert_eq!(
        no_shellcheck_disable::NoShellcheckDisable::ID,
        "repository/no-shellcheck-disable"
    );
    assert_eq!(
        reported_lines("echo\n# shellcheck disable=SC2086\n"),
        vec![2]
    );
}

#[test]
fn every_spelling_of_a_disable_directive_is_reported() {
    for directive in [
        "#shellcheck disable=SC2086",
        "    # shellcheck disable=SC2034,SC2154",
        "# shellcheck source=lib.sh disable=SC1091",
    ] {
        assert_eq!(reported_lines(directive), vec![1], "{directive}");
    }
}

#[test]
fn directives_that_disable_nothing_are_allowed() {
    for line in [
        "# shellcheck source=lib.sh",
        "# shellcheck shell=bash",
        "# shellcheck enable=require-variable-braces",
        "echo \"# shellcheck disable=SC2086\"",
        "# shellcheckdisable=SC2086",
        "# disable shellcheck here",
    ] {
        assert!(reported_lines(line).is_empty(), "{line}");
    }
}
