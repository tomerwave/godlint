use godlint_core::{
    config::Severity,
    rules::{
        Rule, Violation,
        forbidden_filename::{self, ForbiddenFilename},
    },
};

use super::support::{rule_findings, rule_violations};

const ENABLED: &str = "version: 1\nrules:\n  architecture/forbidden-filename:\n    severity: warning\n    names: [shared.ts, shared.go, shared.py, shared.rs, shared.js, form.view.tsx]\n";

#[test]
fn matches_the_complete_basename_in_every_language() {
    assert_eq!(ForbiddenFilename::ID, "architecture/forbidden-filename");

    for name in [
        "shared.ts",
        "shared.js",
        "shared.py",
        "shared.rs",
        "shared.go",
        "form.view.tsx",
    ] {
        for path in [name.to_owned(), format!("nested/path/{name}")] {
            let findings = rule_findings(forbidden_filename::evaluate, &path, "", ENABLED);
            assert_eq!(findings.len(), 1, "{path}");
            assert_eq!(findings[0].severity, Severity::Warning);
            assert_eq!(
                findings[0].violation,
                Violation::ForbiddenFilename {
                    name: name.to_owned()
                }
            );
        }
    }
}

#[test]
fn ignores_other_names_and_directories_with_a_forbidden_name() {
    for path in [
        "shared.ts/file.ts",
        "Shared.ts",
        "shared.tsx",
        "shared.test.ts",
        "unshared.ts",
        "form.tsx",
    ] {
        assert!(
            rule_violations(forbidden_filename::evaluate, path, "", ENABLED).is_empty(),
            "{path}"
        );
    }
}

#[test]
fn names_are_opt_in_and_support_the_common_path_filters() {
    let scoped = format!("{ENABLED}    only-in: [lib/**]\n    allow-in: [lib/compat/**]\n");
    for (path, config) in [
        ("shared.ts", "version: 1\nsuites: [recommended@1]\n"),
        ("shared.ts", "version: 1\n"),
        (
            "shared.ts",
            "version: 1\nrules:\n  architecture/forbidden-filename:\n    severity: error\n",
        ),
        ("tests/shared.ts", scoped.as_str()),
        ("lib/compat/shared.ts", scoped.as_str()),
    ] {
        assert!(rule_violations(forbidden_filename::evaluate, path, "", config).is_empty());
    }
    assert_eq!(
        rule_violations(forbidden_filename::evaluate, "lib/shared.ts", "", &scoped).len(),
        1
    );
}
