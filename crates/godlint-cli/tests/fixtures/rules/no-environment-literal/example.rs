fn host(fallback: &'static str) -> &'static str {
    if fallback.is_empty() {
        "api.staging.example.com"
    } else {
        fallback
    }
}

fn separator() -> char {
    let marker = ':';
    marker
}

fn region<'a>(name: &'a str) -> &'a str {
    if name.is_empty() { "eu-production" } else { name }
}
