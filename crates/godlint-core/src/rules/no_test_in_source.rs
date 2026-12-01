use crate::{
    analyzers::SourceFacts,
    config::{Config, NoTestInSourceRule, Severity},
    glob,
    rules::{Absence, Finding, Languages, Reporting, Rule, Violation, report, when_configured},
    source::{Dialect, Language, SourceRange},
};

const SOURCE_DIRECTORY: &str = "src";

const TEST_FILES: [&str; 4] = ["**/*.test.*", "**/*.spec.*", "**/test_*.py", "**/*_test.py"];

pub struct NoTestInSource;

impl Rule for NoTestInSource {
    const ID: &'static str = "testing/no-test-in-source";

    const LANGUAGES: Languages = Languages::all_but(&[
        (Dialect::Go, Absence::NoSuchConstruct),
        (Dialect::Workflow, Absence::NoSuchConstruct),
    ]);

    type Configuration = NoTestInSourceRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_test_in_source.as_ref(), |rule| {
        report(
            Reporting::of::<NoTestInSource>(rule),
            facts.iter().filter_map(|source| {
                misplaced_test(source)
                    .map(|range| (source.source().text_file(), range, Violation::TestInSource))
            }),
        )
    })
}

fn misplaced_test(facts: &SourceFacts) -> Option<SourceRange> {
    let source = facts.source();
    let path = source.path_text();
    let in_source_directory = path.split('/').any(|segment| segment == SOURCE_DIRECTORY);

    if !in_source_directory {
        return None;
    }

    if glob::matches_any(TEST_FILES, path) {
        return Some(source.full_range());
    }

    let first_rust_test = facts.tests().first().map(|test| test.range());

    first_rust_test.filter(|_| source.language() == Language::Rust)
}
