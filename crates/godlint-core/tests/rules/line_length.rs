use std::path::PathBuf;

use godlint_core::{
    repository::RepositoryFacts,
    rules::{Rule, Violation, line_length},
    source::TextFile,
};

use super::support::config;

const ENABLED: &str = "version: 1\nrules:\n  repository/line-length:\n    severity: error\n";

fn reported(path: &str, text: &str) -> Vec<(usize, Violation)> {
    let file = TextFile::new(PathBuf::from(path), text.to_owned())
        .unwrap_or_else(|error| panic!("creates {path}: {error}"));
    let repository = RepositoryFacts::new(None).with_scripts_and_yaml(vec![file]);

    line_length::evaluate(&repository, &config(ENABLED))
        .into_iter()
        .map(|finding| (finding.line, finding.violation))
        .collect()
}

fn line(length: usize) -> String {
    "x".repeat(length)
}

#[test]
fn a_line_over_one_hundred_characters_is_reported() {
    assert_eq!(line_length::LineLength::ID, "repository/line-length");
    let text = format!("short\n{}\n", line(101));

    assert_eq!(
        reported("deploy.sh", &text),
        vec![(2, Violation::LongLine { length: 101 })]
    );
}

#[test]
fn a_line_of_exactly_one_hundred_characters_is_allowed() {
    assert!(reported("deploy.sh", &line(100)).is_empty());
}

#[test]
fn length_counts_characters_rather_than_bytes() {
    assert!(reported("compose.yaml", &"é".repeat(100)).is_empty());
}

#[test]
fn a_windows_line_ending_is_not_counted() {
    let text = format!("{}\r\nshort\r\n", line(100));

    assert!(reported("compose.yaml", &text).is_empty());
}

#[test]
fn every_long_line_is_reported_on_its_own_line() {
    let text = format!("{}\nshort\n{}", line(120), line(105));

    assert_eq!(
        reported("compose.yaml", &text),
        vec![
            (1, Violation::LongLine { length: 120 }),
            (3, Violation::LongLine { length: 105 }),
        ]
    );
}
