use std::process::ExitCode;

use godlint_core::{
    config::Severity,
    date::Date,
    rules::{Evaluation, Finding, evaluate},
    scan::ScanReport,
};

use crate::{
    report::{self, FORMATS, Format},
    workspace::Workspace,
};

pub const USAGE: &str = "check [--format <format>] [--base <ref>] [paths...]";

pub fn run(arguments: &[String]) -> Option<ExitCode> {
    let [command, paths @ ..] = arguments else {
        return None;
    };

    if command != "check" {
        return None;
    }

    Some(check(paths))
}

fn check(arguments: &[String]) -> ExitCode {
    match run_check(arguments) {
        Ok(exit_code) => exit_code,
        Err(message) => {
            eprintln!("{}", report::visible(&message));
            ExitCode::from(2)
        }
    }
}

fn run_check(arguments: &[String]) -> Result<ExitCode, String> {
    let requested = requested(arguments)?;
    let format = requested.format;
    let workspace = Workspace::prepare(&requested.paths, requested.base.as_deref())?;
    let report = workspace.scan()?;
    let today = Date::today().ok_or_else(|| "Unable to determine the current date.".to_owned())?;
    let findings = evaluate(
        Evaluation {
            facts: &report.facts,
            workflows: &report.workflows,
            repository: &workspace.repository,
        },
        &workspace.config,
        today,
    );

    Ok(report_outcome(
        format,
        &findings,
        &report,
        workspace.config.fail_on,
    ))
}

struct Requested {
    format: Format,
    base: Option<String>,
    paths: Vec<String>,
}

fn requested(arguments: &[String]) -> Result<Requested, String> {
    let mut requested = Requested {
        format: Format::Terminal,
        base: None,
        paths: Vec::new(),
    };
    let mut remaining = arguments.iter();

    while let Some(argument) = remaining.next() {
        requested.take(argument, &mut remaining)?;
    }

    Ok(requested)
}

impl Requested {
    fn take<'a>(
        &mut self,
        argument: &str,
        remaining: &mut impl Iterator<Item = &'a String>,
    ) -> Result<(), String> {
        if let Some(format) = named_format(argument, remaining)? {
            self.format = format;
        } else if let Some(base) = named_base(argument, remaining)? {
            self.base = Some(base);
        } else {
            self.paths.push(argument.to_owned());
        }

        Ok(())
    }
}

fn named_base<'a>(
    argument: &str,
    remaining: &mut impl Iterator<Item = &'a String>,
) -> Result<Option<String>, String> {
    let reference = match argument.strip_prefix("--base") {
        Some("") => remaining.next().map(String::as_str),
        Some(rest) => rest.strip_prefix('='),
        None => return Ok(None),
    };

    match reference.filter(|reference| !reference.trim().is_empty()) {
        Some(reference) => Ok(Some(reference.to_owned())),
        None => Err("--base needs a git revision, such as origin/main.".to_owned()),
    }
}

fn named_format<'a>(
    argument: &str,
    remaining: &mut impl Iterator<Item = &'a String>,
) -> Result<Option<Format>, String> {
    let name = match argument.strip_prefix("--format") {
        Some("") => remaining.next().map(String::as_str),
        Some(rest) => rest.strip_prefix('='),
        None => return Ok(None),
    };

    match name.map(Format::parse) {
        Some(Some(format)) => Ok(Some(format)),
        Some(None) => Err(format!(
            "Unknown format: {}\n\nAvailable formats are {FORMATS}.",
            name.unwrap_or_default()
        )),
        None => Err(format!("--format needs a format. Available are {FORMATS}.")),
    }
}

fn report_outcome(
    format: Format,
    findings: &[Finding],
    report: &ScanReport,
    fail_on: Severity,
) -> ExitCode {
    print_report(format, findings, report);
    print_issues(report);

    if !report.issues.is_empty() {
        return ExitCode::from(2);
    }

    if fails(findings, fail_on) {
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}

fn print_report(format: Format, findings: &[Finding], report: &ScanReport) {
    let body = report::render(format, findings, report);

    if !body.is_empty() {
        println!("{body}");
    } else if !format.is_machine_readable() && report.issues.is_empty() {
        println!("No findings.");
    }
}

fn print_issues(report: &ScanReport) {
    for issue in &report.issues {
        eprintln!(
            "{}: {}",
            report::visible(&issue.path.display().to_string()),
            report::visible(&issue.message)
        );
    }
}

fn fails(findings: &[Finding], fail_on: Severity) -> bool {
    fail_on != Severity::Off && findings.iter().any(|finding| finding.severity >= fail_on)
}
