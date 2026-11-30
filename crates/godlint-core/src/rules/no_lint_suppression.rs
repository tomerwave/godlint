use crate::{
    analyzers::SourceFacts,
    config::{Config, NoLintSuppressionRule, Severity},
    facts::{CommentFact, CommentKind},
    rules::{
        CommentRule, Finding, Reporting, Rule, Violation, collect_findings, evaluate_comment_rule,
        when_configured,
    },
    source::SourceRange,
    suppression::{self, lines, opening},
};

pub struct NoLintSuppression;

const DIRECTIVES: &[&[&str]] = &[
    &["eslint-disable"],
    &["eslint-disable-line"],
    &["eslint-disable-next-line"],
    &["biome-ignore"],
    &["biome-ignore-all"],
    &["biome-ignore-start"],
    &["oxlint-disable"],
    &["oxlint-disable-line"],
    &["oxlint-disable-next-line"],
    &["deno-lint-ignore"],
    &["deno-lint-ignore-file"],
    &["@ts-ignore"],
    &["@ts-expect-error"],
    &["@ts-nocheck"],
    &["noqa"],
    &["ruff:", "noqa"],
    &["flake8:", "noqa"],
    &["type:", "ignore"],
    &["pyright:", "ignore"],
    &["pylint:", "disable"],
    &["pylint:", "disable-next"],
    &["nolint"],
    &["lint:ignore"],
    &["lint:file-ignore"],
];

const GODLINT_DIRECTIVES: &[&[&str]] = &[&[suppression::NEXT_LINE], &[suppression::ENCLOSING]];

const CONTINUATIONS: &str = ":[=(";

impl Rule for NoLintSuppression {
    const ID: &'static str = "policy/no-lint-suppression";

    type Configuration = NoLintSuppressionRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl CommentRule for NoLintSuppression {
    fn check(
        comment: &CommentFact,
        configuration: &Self::Configuration,
    ) -> Vec<(SourceRange, Violation)> {
        if matches!(
            comment.kind(),
            CommentKind::Shebang | CommentKind::Docstring
        ) {
            return Vec::new();
        }

        lines(comment.text())
            .enumerate()
            .find_map(|(index, (_, line))| {
                let opened = opening(line, comment.kind(), index == 0);

                directive(opened, configuration)
            })
            .map(|directive| {
                let violation = Violation::LintSuppression {
                    directive: directive.join(" "),
                };

                (comment.range(), violation)
            })
            .into_iter()
            .collect()
    }
}

fn directive(text: &str, configuration: &NoLintSuppressionRule) -> Option<&'static [&'static str]> {
    let godlint = if configuration.include_godlint {
        GODLINT_DIRECTIVES
    } else {
        &[]
    };

    DIRECTIVES
        .iter()
        .chain(godlint)
        .copied()
        .find(|words| opens_with(text, words))
}

fn opens_with(text: &str, words: &[&str]) -> bool {
    let mut rest = text;

    for word in words {
        let candidate = rest.trim_start();
        let Some(after) = strip_prefix_ignoring_case(candidate, word) else {
            return false;
        };

        rest = after;
    }

    rest.chars()
        .next()
        .is_none_or(|next| next.is_whitespace() || CONTINUATIONS.contains(next))
}

fn strip_prefix_ignoring_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;

    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_lint_suppression.as_ref(), |configuration| {
        let mut findings = evaluate_comment_rule::<NoLintSuppression>(facts, configuration);

        findings.extend(collect_findings(
            facts,
            Reporting::of::<NoLintSuppression>(configuration),
            SourceFacts::lint_attributes,
            |attribute, _| {
                let violation = Violation::LintSuppression {
                    directive: format!("{}(...)", attribute.level()),
                };

                Some((attribute.range(), violation))
            },
        ));

        findings
    })
}
