use godlint_core::{
    config::{LineLimitRule, Severity},
    rules::{Metric, Rule, Violation, file_size::FileSize},
};

use super::support::{file_limits, limit};

fn configuration(max_lines: u32) -> LineLimitRule {
    LineLimitRule {
        severity: Severity::Error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
        max_lines: limit(max_lines),
        skip_blank_lines: true,
        skip_comments: true,
    }
}

fn counting_every_line(max_lines: u32) -> LineLimitRule {
    LineLimitRule {
        skip_blank_lines: false,
        skip_comments: false,
        ..configuration(max_lines)
    }
}

fn violations(path: &str, source: &str, configuration: &LineLimitRule) -> Vec<Violation> {
    file_limits::<FileSize>(path, source, configuration)
}

#[test]
fn reports_a_file_over_its_limit() {
    assert_eq!(FileSize::ID, "maintainability/file-size");
    assert_eq!(
        violations(
            "src/example.rs",
            "// detail\n\nfn example() {\n    run();\n}",
            &configuration(2)
        ),
        vec![Violation::limit(Metric::FileLines, 3, 2)]
    );
}

#[test]
fn accepts_a_file_at_its_limit() {
    assert!(
        violations(
            "src/example.rs",
            "// detail\n\nfn example() {\n    run();\n}",
            &configuration(3)
        )
        .is_empty()
    );
}

#[test]
fn applies_comment_and_blank_line_configuration() {
    let source = "# detail\n\ndef example():\n    run()\n";

    assert!(violations("src/example.py", source, &configuration(2)).is_empty());
    assert_eq!(
        violations("src/example.py", source, &counting_every_line(2)),
        vec![Violation::limit(Metric::FileLines, 4, 2)]
    );
}

#[test]
fn ignores_a_byte_order_mark() {
    let plain = violations(
        "src/plain.rs",
        "// detail\nfn example() {}\n",
        &configuration(1),
    );
    let marked = violations(
        "src/marked.rs",
        "\u{feff}// detail\nfn example() {}\n",
        &configuration(1),
    );

    assert_eq!(plain, marked);
}

#[test]
fn counts_line_endings_consistently() {
    let cases = [
        ("src/unix.rs", "fn a() {}\nfn b() {}\n"),
        ("src/windows.rs", "fn a() {}\r\nfn b() {}\r\n"),
        ("src/unterminated.rs", "fn a() {}\nfn b() {}"),
    ];

    for (path, source) in cases {
        assert_eq!(
            violations(path, source, &configuration(1)),
            vec![Violation::limit(Metric::FileLines, 2, 1)],
            "{path}"
        );
    }
}
