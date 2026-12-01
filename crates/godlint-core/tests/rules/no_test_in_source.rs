use godlint_core::rules::{Rule, Violation, no_test_in_source};

use super::support::rule_violations;

const ENABLED: &str = "version: 1\nrules:\n  testing/no-test-in-source:\n    severity: error\n";

fn reported(path: &str, source: &str) -> bool {
    let violations = rule_violations(no_test_in_source::evaluate, path, source, ENABLED);

    match violations.as_slice() {
        [] => false,
        [Violation::TestInSource] => true,
        other => panic!("unexpected violations: {other:?}"),
    }
}

const RUST_TEST_MODULE: &str = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds() {}\n}\n";

#[test]
fn a_test_file_under_src_is_reported() {
    assert_eq!(
        no_test_in_source::NoTestInSource::ID,
        "testing/no-test-in-source"
    );

    for path in [
        "src/invoice.test.ts",
        "src/billing/invoice.spec.js",
        "packages/api/src/invoice.test.tsx",
        "src/test_invoice.py",
        "src/invoice_test.py",
    ] {
        assert!(reported(path, ""), "{path}");
    }
}

#[test]
fn a_rust_test_module_under_src_is_reported() {
    assert!(reported("src/parser.rs", RUST_TEST_MODULE));
    assert!(reported("crates/core/src/parser.rs", RUST_TEST_MODULE));
}

#[test]
fn a_test_outside_src_is_allowed() {
    assert!(!reported("tests/invoice.test.ts", ""));
    assert!(!reported("tests/parser.rs", RUST_TEST_MODULE));
    assert!(!reported("lib/invoice.test.ts", ""));
    assert!(!reported("source/invoice.test.ts", ""));
}

#[test]
fn ordinary_source_under_src_is_allowed() {
    assert!(!reported("src/invoice.ts", "export const total = 3;"));
    assert!(!reported("src/parser.rs", "pub fn parse() {}\n"));
    assert!(!reported(
        "src/connection.py",
        "def test_connection(host):\n    return host\n"
    ));
}

#[test]
fn a_go_test_beside_its_package_is_allowed() {
    let source = "package billing\n\nimport \"testing\"\n\nfunc TestTotal(t *testing.T) {}\n";

    assert!(!reported("src/billing/invoice_test.go", source));
    assert!(!reported("src/billing/invoice.test.go", source));
}
