use godlint_core::rules::{Rule, Violation, no_lint_suppression};

use super::support::{rule_findings, rule_violations};

const CONFIGURATION: &str =
    "version: 1\nrules:\n  policy/no-lint-suppression:\n    severity: error\n";

const INCLUDING_GODLINT: &str = concat!(
    "version: 1\nrules:\n  policy/no-lint-suppression:\n",
    "    severity: error\n    include-godlint: true\n"
);

fn violations_with(path: &str, source: &str, configuration: &str) -> Vec<Violation> {
    rule_violations(no_lint_suppression::evaluate, path, source, configuration)
}

fn violations(path: &str, source: &str) -> Vec<Violation> {
    violations_with(path, source, CONFIGURATION)
}

fn suppressed(directive: &str) -> Vec<Violation> {
    vec![Violation::LintSuppression {
        directive: directive.to_owned(),
    }]
}

#[test]
fn rule_is_registered() {
    assert_eq!(
        no_lint_suppression::NoLintSuppression::ID,
        "policy/no-lint-suppression"
    );
}

#[test]
fn reports_every_ecmascript_directive() {
    for (comment, directive) in [
        ("// eslint-disable", "eslint-disable"),
        ("/* eslint-disable no-alert */", "eslint-disable"),
        ("// eslint-disable-line no-console", "eslint-disable-line"),
        ("// eslint-disable-next-line", "eslint-disable-next-line"),
        ("// biome-ignore lint: reason", "biome-ignore"),
        ("// biome-ignore-all lint: reason", "biome-ignore-all"),
        ("// biome-ignore-start lint: reason", "biome-ignore-start"),
        ("// oxlint-disable", "oxlint-disable"),
        ("// oxlint-disable-line", "oxlint-disable-line"),
        ("// oxlint-disable-next-line", "oxlint-disable-next-line"),
        ("// deno-lint-ignore no-explicit-any", "deno-lint-ignore"),
        ("// deno-lint-ignore-file", "deno-lint-ignore-file"),
        ("// @ts-ignore", "@ts-ignore"),
        ("// @ts-expect-error: reason", "@ts-expect-error"),
        ("// @ts-nocheck", "@ts-nocheck"),
    ] {
        assert_eq!(
            violations("src/a.ts", comment),
            suppressed(directive),
            "{comment}"
        );
    }
}

#[test]
fn reports_every_python_directive() {
    for (comment, directive) in [
        ("x = 1  # noqa", "noqa"),
        ("x = 1  # noqa: E501", "noqa"),
        ("x = 1  # NOQA", "noqa"),
        ("# ruff: noqa", "ruff: noqa"),
        ("# flake8: noqa", "flake8: noqa"),
        ("x = 1  # type: ignore", "type: ignore"),
        ("x = 1  # type:ignore[assignment]", "type: ignore"),
        (
            "x = 1  # pyright: ignore[reportGeneralTypeIssues]",
            "pyright: ignore",
        ),
        ("# pylint: disable=invalid-name", "pylint: disable"),
        (
            "# pylint:disable-next=unused-import",
            "pylint: disable-next",
        ),
    ] {
        assert_eq!(
            violations("src/a.py", comment),
            suppressed(directive),
            "{comment}"
        );
    }
}

#[test]
fn reports_every_go_directive() {
    for (comment, directive) in [
        ("//nolint", "nolint"),
        ("//nolint:errcheck // reason", "nolint"),
        ("// nolint", "nolint"),
        ("//lint:ignore SA1019 reason", "lint:ignore"),
        ("//lint:file-ignore U1000 reason", "lint:file-ignore"),
    ] {
        let source = format!("package a\n\n{comment}\nfunc f() {{}}\n");

        assert_eq!(
            violations("a.go", &source),
            suppressed(directive),
            "{comment}"
        );
    }
}

#[test]
fn reports_a_directive_on_any_line_of_a_block_comment_once() {
    assert_eq!(
        violations(
            "src/a.ts",
            "/*\n * Generated code.\n * eslint-disable\n * @ts-nocheck\n */"
        ),
        suppressed("eslint-disable")
    );
}

#[test]
fn reports_the_comment_that_carries_the_directive() {
    let findings = rule_findings(
        no_lint_suppression::evaluate,
        "src/a.py",
        "import os\nimport sys  # noqa\n",
        CONFIGURATION,
    );

    assert_eq!(findings.len(), 1);
    assert_eq!((findings[0].line, findings[0].column), (2, 13));
}

#[test]
fn stays_silent_on_prose_that_mentions_a_directive() {
    for (path, source) in [
        ("src/a.ts", "// We never use eslint-disable here."),
        ("src/a.ts", "// eslint-disabled rules live in the config."),
        ("src/a.ts", "// eslint-enable restores a rule."),
        ("src/a.ts", "// noqa-style comments are banned."),
        ("src/a.ts", "// @ts-ignored is not a directive."),
        ("src/a.ts", "const text = \"// eslint-disable\";"),
        ("src/a.py", "# The type: ignore comment is unused here."),
        ("src/a.py", "# type: int"),
        ("src/a.py", "# pylint: enable=invalid-name"),
        ("src/a.py", "# noqable is not a word"),
        ("a.go", "package a\n\n// nolinting is not a word\n"),
    ] {
        assert!(violations(path, source).is_empty(), "{source}");
    }
}

#[test]
fn stays_silent_on_a_shebang_or_a_docstring() {
    assert!(violations("src/a.py", "#!/usr/bin/env -S noqa\n").is_empty());
    assert!(violations("src/a.py", "def f():\n    \"\"\"noqa: prose.\"\"\"\n").is_empty());
}

#[test]
fn ignores_godlint_directives_by_default() {
    for source in [
        "// godlint-ignore-next-line style/no-comments -- reason\nfn f() {}",
        "fn f() {\n    // godlint-ignore-enclosing style/no-comments -- reason\n}",
    ] {
        assert!(violations("src/a.rs", source).is_empty(), "{source}");
    }
}

#[test]
fn reports_godlint_directives_when_asked_to() {
    for (source, directive) in [
        (
            "// godlint-ignore-next-line style/no-comments -- reason\nfn f() {}",
            "godlint-ignore-next-line",
        ),
        (
            "fn f() {\n    // godlint-ignore-enclosing style/no-comments -- reason\n}",
            "godlint-ignore-enclosing",
        ),
    ] {
        assert_eq!(
            violations_with("src/a.rs", source, INCLUDING_GODLINT),
            suppressed(directive),
            "{source}"
        );
    }
}

#[test]
fn reports_other_tools_when_godlint_directives_are_included() {
    assert_eq!(
        violations_with("src/a.ts", "// @ts-ignore", INCLUDING_GODLINT),
        suppressed("@ts-ignore")
    );
}

#[test]
fn reports_rust_attributes_that_lower_a_lint_level() {
    for (source, directive) in [
        ("#![allow(clippy::unwrap_used)]\nfn f() {}", "allow(...)"),
        ("#[allow(dead_code)]\nfn f() {}", "allow(...)"),
        ("#[expect(dead_code)]\nfn f() {}", "expect(...)"),
        (
            "#[cfg_attr(test, allow(dead_code))]\nfn f() {}",
            "allow(...)",
        ),
    ] {
        assert_eq!(
            violations("src/a.rs", source),
            suppressed(directive),
            "{source}"
        );
    }
}

#[test]
fn reports_an_attribute_at_its_level() {
    let findings = rule_findings(
        no_lint_suppression::evaluate,
        "src/a.rs",
        "fn a() {}\n#[allow(dead_code)]\nfn f() {}",
        CONFIGURATION,
    );

    assert_eq!(findings.len(), 1);
    assert_eq!((findings[0].line, findings[0].column), (2, 3));
}

#[test]
fn stays_silent_on_attributes_that_do_not_lower_a_level() {
    for source in [
        "#![deny(clippy::unwrap_used)]\nfn f() {}",
        "#[warn(missing_docs)]\nfn f() {}",
        "#[derive(Debug)]\nstruct S;",
        "#[cfg(test)]\nmod tests {}",
    ] {
        assert!(violations("src/a.rs", source).is_empty(), "{source}");
    }
}

#[test]
fn respects_allow_in() {
    let configuration = concat!(
        "version: 1\nrules:\n  policy/no-lint-suppression:\n",
        "    severity: error\n    allow-in:\n      - src/**\n"
    );

    assert!(
        violations_with("src/a.rs", "#[allow(dead_code)]\nfn f() {}", configuration).is_empty()
    );
    assert!(violations_with("src/a.ts", "// @ts-ignore", configuration).is_empty());
}

#[test]
fn does_nothing_when_unconfigured() {
    assert!(violations_with("src/a.ts", "// @ts-ignore", "version: 1\n").is_empty());
}

#[test]
fn explains_how_to_fix_it() {
    assert_eq!(
        suppressed("@ts-ignore")[0].to_string(),
        "@ts-ignore silences a check; fix the code, or fix the rule upstream, instead of \
         suppressing it."
    );
}
