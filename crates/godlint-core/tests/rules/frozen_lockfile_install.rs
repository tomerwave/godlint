use std::path::PathBuf;

use godlint_core::{
    analyzers::workflow,
    rules::{Violation, frozen_lockfile_install},
    source::TextFile,
};

use super::support::config;

const ENABLED: &str = "version: 1\nrules:\n  ci/frozen-lockfile-install:\n    severity: error\n";

fn reported(command: &str) -> bool {
    let body = format!(
        "jobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: {command}\n"
    );
    let file = TextFile::new(PathBuf::from(".github/workflows/ci.yml"), body)
        .unwrap_or_else(|error| panic!("creates workflow: {error}"));
    let facts = workflow::read(&file).unwrap_or_else(|error| panic!("reads workflow: {error}"));

    !frozen_lockfile_install::evaluate(std::slice::from_ref(&facts), &config(ENABLED)).is_empty()
}

#[test]
fn reports_an_install_that_can_change_the_lockfile() {
    for command in [
        "npm install",
        "yarn install",
        "pnpm install",
        "pip install -r requirements.txt",
        "poetry install",
        "bundle install",
        "cargo build --release",
        "cargo test",
        "uv sync",
    ] {
        assert!(reported(command), "{command}");
    }
}

#[test]
fn accepts_an_install_pinned_to_the_lockfile() {
    for command in [
        "npm ci",
        "yarn install --frozen-lockfile",
        "pnpm install --frozen-lockfile",
        "pip install -r requirements.txt --require-hashes",
        "poetry install --no-update",
        "bundle install --frozen",
        "cargo build --locked",
        "cargo test --locked",
        "uv sync --locked",
        "npm install --global npm@latest",
    ] {
        assert!(!reported(command), "{command}");
    }
}

#[test]
fn violation_message_names_the_remedy() {
    assert_eq!(
        Violation::DependencyPolicy { message: "This step uses npm install without pinning to the committed lockfile; use npm ci instead.".to_owned() }
        .to_string(),
        "This step uses npm install without pinning to the committed lockfile; use npm ci instead."
    );
}
