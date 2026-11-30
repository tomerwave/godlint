#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::process::{Command, Output};

#[path = "support/temporary.rs"]
mod temporary;

use temporary::TemporaryDirectory;

const ENABLED: &str = "version: 1\nrules:\n  git/accepted-adr-immutable:\n    severity: error\n";

const ACCEPTED: &str = "# 1\n\nStatus: Accepted\n\nBody.\n";

fn git(directory: &TemporaryDirectory, arguments: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=Godlint",
            "-c",
            "user.email=godlint@example.invalid",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(arguments)
        .current_dir(directory.path())
        .status()
        .unwrap_or_else(|error| panic!("runs git: {error}"));

    assert!(status.success(), "git {arguments:?} failed");
}

fn committed(files: &[(&str, &str)]) -> TemporaryDirectory {
    let directory = TemporaryDirectory::new("base");
    for (path, contents) in files {
        directory.write(path, contents);
    }
    git(&directory, &["init", "--quiet"]);
    git(&directory, &["add", "--all"]);
    git(&directory, &["commit", "--quiet", "--message", "base"]);
    directory
}

fn check(directory: &TemporaryDirectory, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_godlint"))
        .arg("check")
        .args(arguments)
        .current_dir(directory.path())
        .env_remove("GITHUB_HEAD_REF")
        .output()
        .unwrap_or_else(|error| panic!("runs godlint: {error}"))
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn an_edit_is_reported_only_when_a_base_is_given() {
    let directory = committed(&[("godlint.yaml", ENABLED), ("docs/adr/0001-a.md", ACCEPTED)]);
    directory.write(
        "docs/adr/0001-a.md",
        "# 1\n\nStatus: Accepted\n\nChanged.\n",
    );

    let without = check(&directory, &["."]);
    let spaced = check(&directory, &["--base", "HEAD", "."]);
    let joined = check(&directory, &["--base=HEAD", "."]);

    assert_eq!(without.status.code(), Some(0), "{}", stderr(&without));
    for output in [spaced, joined] {
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(stdout(&output).contains("docs/adr/0001-a.md:5:1"));
    }
}

#[test]
fn the_base_is_read_relative_to_a_configuration_below_the_repository_root() {
    let directory = committed(&[
        ("service/godlint.yaml", ENABLED),
        ("service/docs/adr/0001-a.md", ACCEPTED),
        ("docs/adr/0001-a.md", ACCEPTED),
    ]);
    directory.write("service/docs/adr/0001-a.md", "Changed.\n");
    std::fs::remove_file(directory.path().join("docs/adr/0001-a.md")).unwrap();

    let output = check(&directory, &["--base", "HEAD", "service"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "docs/adr/0001-a.md:1:1: error[git/accepted-adr-immutable] This ADR was accepted on the \
base, so its text cannot change; record the new decision in a new ADR that supersedes it.\n"
    );
}

#[test]
fn a_record_excluded_by_configuration_is_not_judged() {
    let configuration = format!("{ENABLED}exclude: [docs/adr/0001-a.md]\n");
    let directory = committed(&[
        ("godlint.yaml", &configuration),
        ("docs/adr/0001-a.md", ACCEPTED),
    ]);
    std::fs::remove_file(directory.path().join("docs/adr/0001-a.md")).unwrap();

    let output = check(&directory, &["--base", "HEAD", "."]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
}

#[test]
fn a_base_that_names_no_commit_is_an_error() {
    let directory = committed(&[("godlint.yaml", ENABLED)]);

    let output = check(&directory, &["--base", "no-such-branch", "."]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Unable to resolve the base no-such-branch"));
}

#[test]
fn a_base_is_resolved_even_when_no_rule_needs_it() {
    let directory = committed(&[("godlint.yaml", "version: 1\n")]);

    assert_eq!(
        check(&directory, &["--base", "HEAD", "."]).status.code(),
        Some(0)
    );
    assert_eq!(
        check(&directory, &["--base", "nothing", "."]).status.code(),
        Some(2)
    );
}

#[test]
fn a_base_outside_a_repository_is_an_error() {
    let directory = TemporaryDirectory::new("no-repository");
    directory.write("godlint.yaml", ENABLED);

    assert_eq!(
        check(&directory, &["--base", "HEAD", "."]).status.code(),
        Some(2)
    );
}

#[test]
fn a_base_flag_without_a_revision_is_an_error() {
    let directory = committed(&[("godlint.yaml", ENABLED)]);

    for arguments in [
        &["--base"][..],
        &["--base="],
        &["--base", " "],
        &["--baseline"],
    ] {
        let output = check(&directory, arguments);

        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(
            stderr(&output).contains("--base needs a git revision"),
            "{arguments:?}"
        );
    }
}

#[test]
fn a_binary_file_at_the_base_is_skipped_rather_than_fatal() {
    let directory = TemporaryDirectory::new("binary");
    directory.write("godlint.yaml", ENABLED);
    std::fs::create_dir_all(directory.path().join("docs/adr")).unwrap();
    std::fs::write(
        directory.path().join("docs/adr/0001-a.md"),
        [0xff, 0xfe, 0x00],
    )
    .unwrap();
    git(&directory, &["init", "--quiet"]);
    git(&directory, &["add", "--all"]);
    git(&directory, &["commit", "--quiet", "--message", "base"]);
    std::fs::remove_file(directory.path().join("docs/adr/0001-a.md")).unwrap();

    assert_eq!(
        check(&directory, &["--base", "HEAD", "."]).status.code(),
        Some(0)
    );
}
