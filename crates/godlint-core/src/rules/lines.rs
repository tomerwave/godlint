use crate::{
    rules::{Finding, Reporting, Rule, Violation, report},
    source::{SourceRange, TextFile},
};

pub(crate) type LineCheck = fn(&str) -> Option<Violation>;

pub(crate) fn evaluate_lines<'files, R: Rule>(
    files: impl IntoIterator<Item = &'files TextFile>,
    configuration: &R::Configuration,
    check: LineCheck,
) -> Vec<Finding> {
    report(
        Reporting::of::<R>(configuration),
        files.into_iter().flat_map(move |file| {
            lines(file).filter_map(move |(range, line)| {
                check(line).map(|violation| (file, range, violation))
            })
        }),
    )
}

fn lines(file: &TextFile) -> impl Iterator<Item = (SourceRange, &str)> {
    let mut start = 0;

    file.text().split_inclusive('\n').map(move |raw| {
        let line = raw.trim_end_matches(['\n', '\r']);
        let range = SourceRange::new(start, start + line.len());
        start += raw.len();

        (range, line)
    })
}
