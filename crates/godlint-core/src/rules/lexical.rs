use crate::{analyzers::SourceFacts, source::SourceRange};

pub(crate) fn code_text(facts: &SourceFacts) -> String {
    let mut code = facts.source().source().to_owned();
    for comment in facts.comments() {
        let span = comment.range().start()..comment.range().end();
        let blank = " ".repeat(span.len());
        code.replace_range(span, &blank);
    }
    code
}

pub(crate) fn literals(source: &str) -> Vec<(SourceRange, String)> {
    scan(source, |_| true)
}

pub(crate) fn code_literals(code: &str) -> Vec<(SourceRange, String)> {
    scan(code, |quote| quote != b'\'')
}

fn scan(source: &str, spans_lines: fn(u8) -> bool) -> Vec<(SourceRange, String)> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < source.len() {
        match literal_at(source, index, spans_lines) {
            Some((range, value, next)) => {
                result.push((range, value));
                index = next;
            }
            None => index += 1,
        }
    }
    result
}

fn literal_at(
    source: &str,
    start: usize,
    spans_lines: fn(u8) -> bool,
) -> Option<(SourceRange, String, usize)> {
    let bytes = source.as_bytes();
    let quote = bytes[start];
    if !matches!(quote, b'\'' | b'"' | b'`') {
        return None;
    }
    let mut index = start + 1;
    while index < source.len() && bytes[index] != quote {
        if bytes[index] == b'\n' && !spans_lines(quote) {
            return None;
        }
        index += width_at(bytes[index]);
    }
    (index < source.len()).then(|| {
        (
            SourceRange::new(start, index + 1),
            source[start + 1..index].to_owned(),
            index + 1,
        )
    })
}

fn width_at(byte: u8) -> usize {
    if byte == b'\\' { 2 } else { 1 }
}
