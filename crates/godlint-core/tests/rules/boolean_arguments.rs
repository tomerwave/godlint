use godlint_core::rules::{Rule, Violation, boolean_arguments};

use super::support::rule_violations;

const ENABLED: &str =
    "version: 1\nrules:\n  maintainability/boolean-arguments:\n    severity: error\n";

fn violations(path: &str, source: &str) -> Vec<Violation> {
    rule_violations(boolean_arguments::evaluate, path, source, ENABLED)
}

fn reported(callee: &str, count: usize) -> Vec<Violation> {
    vec![Violation::BooleanArguments {
        callee: callee.to_owned(),
        count,
    }]
}

#[test]
fn two_bare_booleans_are_reported_in_every_language() {
    assert_eq!(
        boolean_arguments::BooleanArguments::ID,
        "maintainability/boolean-arguments"
    );
    let cases = [
        ("src/a.ts", "status(true, false);"),
        ("src/a.js", "status(true, false);"),
        ("src/a.py", "status(True, False)"),
        ("src/a.rs", "fn a() { status(true, false); }"),
        ("src/a.go", "package a\nfunc a() { status(true, false) }"),
    ];

    for (path, source) in cases {
        assert_eq!(violations(path, source), reported("status", 2), "{path}");
    }
}

#[test]
fn the_count_includes_every_bare_boolean() {
    assert_eq!(
        violations("src/a.ts", "render(true, 'title', false, true);"),
        reported("render", 3)
    );
}

#[test]
fn one_bare_boolean_is_allowed() {
    assert!(violations("src/a.ts", "enable(true);").is_empty());
    assert!(violations("src/a.ts", "render(true, 'title', 0);").is_empty());
}

#[test]
fn named_and_option_arguments_are_not_bare() {
    assert!(violations("src/a.py", "status(verbose=True, colour=False)").is_empty());
    assert!(violations("src/a.py", "status(True, colour=False)").is_empty());
    assert!(violations("src/a.ts", "status({ verbose: true, colour: false });").is_empty());
}

#[test]
fn boolean_lookalikes_are_not_booleans() {
    assert!(violations("src/a.ts", "status('true', 'false');").is_empty());
    assert!(violations("src/a.py", "status(true, false)").is_empty());
}

#[test]
fn a_macro_is_not_reported() {
    assert!(violations("src/a.rs", "fn a() { flags!(true, false); }").is_empty());
}
