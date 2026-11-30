use crate::{
    config::{AcceptedAdrImmutableRule, Config, Severity},
    facts::BaseFileFact,
    repository::RepositoryFacts,
    rules::{Finding, Languages, Reporting, Rule, Violation, report, when_configured},
    source::{SourceRange, TextFile},
};

pub struct AcceptedAdrImmutable;

impl Rule for AcceptedAdrImmutable {
    const ID: &'static str = "git/accepted-adr-immutable";

    const LANGUAGES: Languages = Languages::REPOSITORY;

    type Configuration = AcceptedAdrImmutableRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

type Reported<'a> = (&'a TextFile, SourceRange, Violation);

pub fn evaluate(repository: &RepositoryFacts, config: &Config) -> Vec<Finding> {
    when_configured(config.rules.accepted_adr_immutable.as_ref(), |rule| {
        report(
            Reporting::of::<AcceptedAdrImmutable>(rule),
            repository
                .base_files()
                .iter()
                .filter(|file| is_record(file.base().path_text(), &rule.directory))
                .filter(|file| was_accepted(file.base().text(), rule))
                .filter_map(|file| judge(file, rule)),
        )
    })
}

fn is_record(path: &str, directory: &str) -> bool {
    let directory = directory.trim_end_matches('/');
    path.strip_prefix(directory)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.rsplit('/').next())
        .is_some_and(|name| {
            name.starts_with(|first: char| first.is_ascii_digit()) && name.ends_with(".md")
        })
}

fn was_accepted(text: &str, rule: &AcceptedAdrImmutableRule) -> bool {
    statuses(text)
        .next()
        .is_some_and(|(_, status)| starts_with_any(status, &rule.accepted))
}

fn judge<'a>(file: &'a BaseFileFact, rule: &AcceptedAdrImmutableRule) -> Option<Reported<'a>> {
    let Some(current) = file.current() else {
        let start = SourceRange::new(0, 0);
        return Some((file.base(), start, Violation::RemovedAcceptedAdr));
    };

    if let Some(range) = first_edit(file.base().text(), current) {
        return Some((current, range, Violation::EditedAcceptedAdr));
    }

    disallowed_status(current, rule).map(|range| {
        let superseded = rule.superseded.clone();
        (current, range, Violation::AcceptedAdrStatus { superseded })
    })
}

fn first_edit(base: &str, current: &TextFile) -> Option<SourceRange> {
    let mut before = body(base);
    let mut after = body(current.text());

    loop {
        match (before.next(), after.next()) {
            (None, None) => return None,
            (Some((_, old)), Some((range, new))) if old != new => return Some(range),
            (None, Some((range, _))) => return Some(range),
            (Some(_), None) => return Some(last_line(current.text())),
            (Some(_), Some(_)) => {}
        }
    }
}

fn disallowed_status(current: &TextFile, rule: &AcceptedAdrImmutableRule) -> Option<SourceRange> {
    let mut found = statuses(current.text()).peekable();

    if found.peek().is_none() {
        return Some(SourceRange::new(0, 0));
    }

    found
        .find(|(_, status)| {
            !starts_with_any(status, &rule.accepted) && !starts_with_any(status, &rule.superseded)
        })
        .map(|(range, _)| range)
}

fn starts_with_any(status: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|prefix| {
        status
            .get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    })
}

fn body(text: &str) -> impl Iterator<Item = (SourceRange, &str)> {
    lines(text).filter(|(_, line)| status(line).is_none())
}

fn statuses(text: &str) -> impl Iterator<Item = (SourceRange, &str)> {
    lines(text).filter_map(|(range, line)| status(line).map(|status| (range, status)))
}

fn status(line: &str) -> Option<&str> {
    let unmarked = line.trim_start_matches(|character: char| {
        character.is_whitespace() || character == '*' || character == '-'
    });
    let (key, value) = unmarked.split_once(':')?;
    let key = key.trim_end_matches('*');

    key.eq_ignore_ascii_case("status")
        .then(|| value.trim_start_matches('*').trim())
}

fn last_line(text: &str) -> SourceRange {
    lines(text)
        .last()
        .map_or(SourceRange::new(0, 0), |(range, _)| range)
}

fn lines(text: &str) -> impl Iterator<Item = (SourceRange, &str)> {
    let mut start = 0;

    text.split_inclusive('\n').map(move |raw| {
        let range = SourceRange::new(start, start + raw.len());
        start += raw.len();
        (range, raw.trim_end_matches(['\n', '\r']))
    })
}
