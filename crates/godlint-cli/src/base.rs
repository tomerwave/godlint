use std::{path::Path, process::Command};

use godlint_core::source::TextFile;

pub fn read(root: &Path, reference: &str, directories: &[String]) -> Result<Vec<TextFile>, String> {
    let commit = resolve(root, reference)?;
    let mut files = Vec::new();

    for directory in directories {
        files.extend(directory_files(root, &commit, directory)?);
    }

    Ok(files)
}

fn directory_files(root: &Path, commit: &str, directory: &str) -> Result<Vec<TextFile>, String> {
    let mut files = Vec::new();

    for path in listed(root, commit, directory)? {
        files.extend(file(root, commit, &path)?);
    }

    Ok(files)
}

fn resolve(root: &Path, reference: &str) -> Result<String, String> {
    let revision = format!("{reference}^{{commit}}");
    let output = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &revision,
        ],
    )
    .and_then(|bytes| String::from_utf8(bytes).ok())
    .ok_or_else(|| unresolved(reference))?;

    Ok(output.trim().to_owned())
}

fn unresolved(reference: &str) -> String {
    format!(
        "Unable to resolve the base {reference}: it names no commit in this repository. Fetch it \
first, for example with git fetch origin {reference}."
    )
}

fn listed(root: &Path, commit: &str, directory: &str) -> Result<Vec<String>, String> {
    let output = git(
        root,
        &[
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            commit,
            "--",
            directory,
        ],
    )
    .and_then(|bytes| String::from_utf8(bytes).ok())
    .ok_or_else(|| format!("Unable to list {directory} at the base {commit}."))?;

    Ok(output
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

fn file(root: &Path, commit: &str, path: &str) -> Result<Option<TextFile>, String> {
    let object = format!("{commit}:./{path}");
    let bytes = git(root, &["show", &object])
        .ok_or_else(|| format!("Unable to read {path} at the base {commit}."))?;

    Ok(String::from_utf8(bytes)
        .ok()
        .and_then(|text| TextFile::new(path.into(), text).ok()))
}

fn git(root: &Path, arguments: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(arguments)
        .output()
        .ok()?;

    output.status.success().then_some(output.stdout)
}
