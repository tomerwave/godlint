use godlint_core::rules::{Rule, Violation, no_environment_literal};

use super::support::{rule_findings, rule_violations};

const CONFIGURATION: &str = "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [staging, production]\n";

fn violations(path: &str, source: &str) -> Vec<Violation> {
    rule_violations(
        no_environment_literal::evaluate,
        path,
        source,
        CONFIGURATION,
    )
}

fn named(value: &str, name: &str) -> Violation {
    Violation::EnvironmentLiteral {
        value: value.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn rule_is_registered() {
    assert_eq!(
        no_environment_literal::NoEnvironmentLiteral::ID,
        "architecture/no-environment-literal"
    );
}

#[test]
fn reports_a_name_bounded_by_every_separator_or_an_edge() {
    for value in [
        "staging",
        "STAGING",
        "api.staging.example.com",
        "staging.example.com",
        "api.staging",
        "monada-staging",
        "staging-ready",
        "uploads_staging",
        "/srv/staging/",
        "jobs:staging",
        "staging:jobs",
    ] {
        assert_eq!(
            violations("x.ts", &format!("const value = \"{value}\";\n")),
            vec![named(value, "staging")],
            "{value}"
        );
    }
}

#[test]
fn stays_silent_on_prose_and_on_a_name_inside_a_word() {
    for value in [
        "not for staging use",
        "prestaging",
        "stagings",
        "staging!",
        "@staging",
        "",
    ] {
        assert!(
            violations("x.ts", &format!("const value = \"{value}\";\n")).is_empty(),
            "{value}"
        );
    }
}

#[test]
fn reads_every_quote_style() {
    assert_eq!(
        violations("x.ts", "const a = 'staging';\nconst b = `production`;\n"),
        vec![
            named("staging", "staging"),
            named("production", "production")
        ]
    );
}

#[test]
fn reports_the_first_configured_name_a_literal_carries() {
    assert_eq!(
        violations("x.py", "value = \"production-to-staging\"\n"),
        vec![named("production-to-staging", "staging")]
    );
}

#[test]
fn matches_a_configured_name_in_any_case() {
    let configuration = "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [Staging]\n";

    assert_eq!(
        rule_violations(
            no_environment_literal::evaluate,
            "x.py",
            "value = \"staging\"\n",
            configuration
        ),
        vec![named("staging", "Staging")]
    );
}

#[test]
fn matches_a_name_that_itself_contains_a_separator() {
    let configuration = "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [eu-production]\n";

    assert_eq!(
        rule_violations(
            no_environment_literal::evaluate,
            "x.py",
            "a = \"api.eu-production.example.com\"\nb = \"production\"\n",
            configuration
        ),
        vec![named("api.eu-production.example.com", "eu-production")]
    );
}

#[test]
fn ignores_comments_and_docstrings() {
    let source = "def host():\n    \"\"\"Uses 'staging' when local.\"\"\"\n    # don't use \"staging\"\n    return \"production\"\n";

    assert_eq!(
        violations("x.py", source),
        vec![named("production", "production")]
    );
}

#[test]
fn an_apostrophe_in_a_comment_does_not_swallow_the_code_after_it() {
    let source = "// don't hard-code hosts\nconst host = \"staging\";\n";

    assert_eq!(
        violations("x.ts", source),
        vec![named("staging", "staging")]
    );
}

#[test]
fn a_rust_lifetime_does_not_swallow_the_literal_after_it() {
    let source = "fn host(fallback: &'static str) -> &str {\n    \"staging\"\n}\n";

    assert_eq!(
        violations("x.rs", source),
        vec![named("staging", "staging")]
    );
}

#[test]
fn reads_a_go_raw_string() {
    assert_eq!(
        violations("x.go", "package main\n\nconst path = `/srv/production`\n"),
        vec![named("/srv/production", "production")]
    );
}

#[test]
fn reports_at_the_literal() {
    let findings = rule_findings(
        no_environment_literal::evaluate,
        "x.ts",
        "const a = 1;\nconst host = \"staging\";\n",
        CONFIGURATION,
    );

    assert_eq!(findings.len(), 1);
    assert_eq!((findings[0].line, findings[0].column), (2, 14));
    assert_eq!(
        (findings[0].range.start(), findings[0].range.end()),
        (26, 35)
    );
}

#[test]
fn an_empty_name_list_reports_nothing() {
    let configuration =
        "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n";

    assert!(
        rule_violations(
            no_environment_literal::evaluate,
            "x.ts",
            "const host = \"staging\";\n",
            configuration
        )
        .is_empty()
    );
}

#[test]
fn allow_in_exempts_a_path() {
    let configuration = "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [staging]\n    allow-in: [infra/**]\n";

    assert!(
        rule_violations(
            no_environment_literal::evaluate,
            "infra/stack.ts",
            "const host = \"staging\";\n",
            configuration
        )
        .is_empty()
    );
}

#[test]
fn describes_the_environment_it_found() {
    assert_eq!(
        named("api.staging.example.com", "staging").to_string(),
        "\"api.staging.example.com\" names the staging environment; give each build its own \
         environment through configuration instead."
    );
}

#[test]
fn a_template_literal_spans_lines() {
    assert_eq!(
        violations("x.ts", "const a = `\n/srv/staging`;\n"),
        vec![named("\n/srv/staging", "staging")]
    );
}

#[test]
fn an_unterminated_literal_reports_nothing() {
    assert!(violations("x.ts", "const a = \"staging").is_empty());
}

#[test]
fn an_escaped_quote_does_not_end_the_literal() {
    assert_eq!(
        violations("x.ts", "const a = \"x\\\"y\";\nconst b = \"staging\";\n"),
        vec![named("staging", "staging")]
    );
}

#[test]
fn reading_resumes_after_the_closing_quote() {
    assert_eq!(
        violations("x.ts", "const hosts = [\"a\", \"staging\"];\n"),
        vec![named("staging", "staging")]
    );
}
