use std::path::PathBuf;

use godlint_core::{
    config::Config,
    facts::BaseFileFact,
    repository::RepositoryFacts,
    rules::{Finding, Violation, accepted_adr_immutable},
    source::TextFile,
};

const ENABLED: &str = "version: 1\nrules:\n  git/accepted-adr-immutable:\n    severity: error\n";

const ACCEPTED: &str = "# 1. Use Rust\n\nStatus: Accepted\n\nWe use Rust.\n";

const RECORD: &str = "docs/adr/0001-use-rust.md";

fn text(path: &str, body: &str) -> TextFile {
    TextFile::new(PathBuf::from(path), body.to_owned())
        .unwrap_or_else(|error| panic!("reads {path}: {error}"))
}

fn config(body: &str) -> Config {
    yaml_serde::from_str(body).unwrap_or_else(|error| panic!("reads configuration: {error}"))
}

fn findings_at(path: &str, base: &str, current: Option<&str>, configuration: &str) -> Vec<Finding> {
    let fact = BaseFileFact::new(text(path, base), current.map(|body| text(path, body)));
    let repository = RepositoryFacts::new(None).with_base_files(vec![fact]);

    accepted_adr_immutable::evaluate(&repository, &config(configuration))
}

fn findings(base: &str, current: Option<&str>) -> Vec<Finding> {
    findings_at(RECORD, base, current, ENABLED)
}

fn violations(base: &str, current: Option<&str>) -> Vec<Violation> {
    findings(base, current)
        .into_iter()
        .map(|finding| finding.violation)
        .collect()
}

fn lines(base: &str, current: Option<&str>) -> Vec<usize> {
    findings(base, current)
        .into_iter()
        .map(|finding| finding.line)
        .collect()
}

#[test]
fn an_unchanged_accepted_record_passes() {
    assert!(violations(ACCEPTED, Some(ACCEPTED)).is_empty());
}

#[test]
fn line_endings_and_a_final_newline_are_not_edits() {
    let windows = "# 1. Use Rust\r\n\r\nStatus: Accepted\r\n\r\nWe use Rust.";

    assert!(violations(ACCEPTED, Some(windows)).is_empty());
}

#[test]
fn an_edited_body_is_reported_on_the_first_changed_line() {
    let edited = "# 1. Use Rust\n\nStatus: Accepted\n\nWe use Go.\n";

    assert_eq!(
        violations(ACCEPTED, Some(edited)),
        [Violation::EditedAcceptedAdr]
    );
    assert_eq!(lines(ACCEPTED, Some(edited)), [5]);
}

#[test]
fn an_added_line_is_an_edit() {
    let added = "# 1. Use Rust\n\nStatus: Accepted\n\nWe use Rust.\nAnd Go.\n";

    assert_eq!(lines(ACCEPTED, Some(added)), [6]);
}

#[test]
fn a_removed_line_is_reported_on_the_last_line() {
    let shortened = "# 1. Use Rust\n\nStatus: Accepted\n";

    assert_eq!(
        violations(ACCEPTED, Some(shortened)),
        [Violation::EditedAcceptedAdr]
    );
    assert_eq!(lines(ACCEPTED, Some(shortened)), [3]);
}

#[test]
fn an_emptied_record_is_reported_on_its_first_line() {
    assert_eq!(lines(ACCEPTED, Some("")), [1]);
}

#[test]
fn a_deleted_or_renamed_record_is_reported_at_its_base_path() {
    let found = findings(ACCEPTED, None);

    assert_eq!(
        found
            .iter()
            .map(|finding| (finding.violation.clone(), finding.line))
            .collect::<Vec<_>>(),
        [(Violation::RemovedAcceptedAdr, 1)]
    );
    assert_eq!(found[0].path, PathBuf::from(RECORD));
}

#[test]
fn superseding_is_the_one_permitted_change() {
    let superseded =
        "# 1. Use Rust\n\nStatus: Superseded by [ADR-0007](0007-go.md)\n\nWe use Rust.\n";

    assert!(violations(ACCEPTED, Some(superseded)).is_empty());
}

#[test]
fn any_other_status_is_reported_on_the_status_line() {
    let rejected = "# 1. Use Rust\n\nStatus: Deprecated\n\nWe use Rust.\n";

    assert_eq!(
        violations(ACCEPTED, Some(rejected)),
        [Violation::AcceptedAdrStatus {
            superseded: vec!["Superseded by".to_owned()]
        }]
    );
    assert_eq!(lines(ACCEPTED, Some(rejected)), [3]);
}

#[test]
fn a_second_status_line_must_be_permitted_too() {
    let doubled = "# 1. Use Rust\n\nStatus: Accepted\nStatus: Rejected\n\nWe use Rust.\n";

    assert_eq!(lines(ACCEPTED, Some(doubled)), [4]);
}

#[test]
fn a_removed_status_line_is_reported_on_the_first_line() {
    let base = "Status: Accepted\n# 1\n";

    assert_eq!(
        violations(base, Some("# 1\n")),
        [Violation::AcceptedAdrStatus {
            superseded: vec!["Superseded by".to_owned()]
        }]
    );
    assert_eq!(lines(base, Some("# 1\n")), [1]);
}

#[test]
fn a_record_that_was_not_accepted_may_change() {
    let proposed = "# 1\n\nStatus: Proposed\n\nDraft.\n";

    assert!(violations(proposed, Some("# 1\n\nStatus: Accepted\n\nFinal.\n")).is_empty());
    assert!(violations(proposed, None).is_empty());
    assert!(violations("# 1\n\nNo status here.\n", None).is_empty());
}

#[test]
fn the_first_status_line_decides_whether_it_was_accepted() {
    let base = "Status: Proposed\nStatus: Accepted\n\nDraft.\n";

    assert!(violations(base, None).is_empty());
}

#[test]
fn status_spellings_are_matched_without_case() {
    for base in [
        "---\nstatus: accepted\n---\n\nBody.\n",
        "* Status: Accepted\n\nBody.\n",
        "- **Status:** Accepted\n\nBody.\n",
        "**Status**: ACCEPTED\n\nBody.\n",
    ] {
        assert_eq!(
            violations(base, Some("Body changed.\n")).len(),
            1,
            "{base:?} is accepted"
        );
    }
}

#[test]
fn a_status_shorter_than_a_keyword_is_not_accepted() {
    assert!(violations("Status: Acc\n\nBody.\n", None).is_empty());
    assert!(violations("Status: é\n\nBody.\n", None).is_empty());
    assert!(violations("Statusless: Accepted\n\nBody.\n", None).is_empty());
}

#[test]
fn only_numbered_markdown_records_in_the_directory_are_judged() {
    for path in [
        "docs/adr/README.md",
        "docs/adr/template.md",
        "docs/adr/0001-use-rust.txt",
        "docs/adrs/0001-use-rust.md",
        "other/docs/adr/0001-use-rust.md",
        "docs/adr0001-use-rust.md",
    ] {
        assert!(
            findings_at(path, ACCEPTED, None, ENABLED).is_empty(),
            "{path} is not a record"
        );
    }

    assert_eq!(
        findings_at("docs/adr/nested/0002-x.md", ACCEPTED, None, ENABLED).len(),
        1
    );
}

#[test]
fn the_directory_and_statuses_are_configurable() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  git/accepted-adr-immutable:\n",
        "    severity: error\n",
        "    directory: architecture/decisions/\n",
        "    accepted: [Approved]\n",
        "    superseded: [Replaced by, Deprecated]\n",
    );
    let path = "architecture/decisions/0003-x.md";
    let base = "Status: Approved\n\nBody.\n";

    assert_eq!(findings_at(path, base, None, configuration).len(), 1);
    assert!(findings_at(path, "Status: Accepted\n\nBody.\n", None, configuration).is_empty());
    assert!(
        findings_at(
            path,
            base,
            Some("Status: Deprecated\n\nBody.\n"),
            configuration
        )
        .is_empty()
    );
    assert!(
        findings_at(
            path,
            base,
            Some("Status: Replaced by 4\n\nBody.\n"),
            configuration
        )
        .is_empty()
    );
    assert_eq!(
        findings_at(
            path,
            base,
            Some("Status: Superseded by 4\n\nBody.\n"),
            configuration
        )
        .len(),
        1
    );
    assert!(findings_at(RECORD, ACCEPTED, None, configuration).is_empty());
}

#[test]
fn allow_in_exempts_a_record_and_off_reports_nothing() {
    let allowed = format!("{ENABLED}    allow-in: [{RECORD}]\n");
    let off = "version: 1\nrules:\n  git/accepted-adr-immutable:\n    severity: off\n";

    assert!(findings_at(RECORD, ACCEPTED, None, &allowed).is_empty());
    assert!(findings_at(RECORD, ACCEPTED, None, off).is_empty());
    assert!(findings_at(RECORD, ACCEPTED, None, "version: 1\n").is_empty());
}

#[test]
fn without_a_base_there_is_nothing_to_report() {
    let repository = RepositoryFacts::new(None);

    assert!(accepted_adr_immutable::evaluate(&repository, &config(ENABLED)).is_empty());
}
