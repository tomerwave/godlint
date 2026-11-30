use godlint_core::analyzers::analyze;

use super::source;

fn levels(path: &str, contents: &str) -> Vec<(String, usize)> {
    let facts =
        analyze(&source(path, contents)).unwrap_or_else(|error| panic!("analyzes {path}: {error}"));

    facts
        .lint_attributes()
        .iter()
        .map(|attribute| (attribute.level().to_owned(), attribute.range().start()))
        .collect()
}

fn level(name: &str, start: usize) -> (String, usize) {
    (name.to_owned(), start)
}

#[test]
fn reads_outer_and_inner_lint_attributes_that_lower_a_level() {
    assert_eq!(
        levels(
            "a.rs",
            "#![allow(unused)]\n#[expect(dead_code)]\nfn quiet() {}"
        ),
        vec![level("allow", 3), level("expect", 20)]
    );
}

#[test]
fn reads_a_level_lowered_under_cfg_attr() {
    assert_eq!(
        levels("a.rs", "#[cfg_attr(test, allow(unused))]\nfn quiet() {}"),
        vec![level("allow", 17)]
    );
}

#[test]
fn ignores_attributes_that_do_not_lower_a_level() {
    for contents in [
        "#[deny(unused)]\nfn strict() {}",
        "#[warn(unused)]\nfn strict() {}",
        "#[derive(Debug)]\nstruct Shape;",
        "#[cfg(test)]\nmod tests {}",
        "#[cfg_attr(test, derive(Debug))]\nstruct Shape;",
        "#[cfg_attr(allow, deny(unused))]\nfn strict() {}",
        "#[cfg(all(allow(x)))]\nfn strict() {}",
        "#[doc(allow)]\nfn strict() {}",
        "fn allow() {}\nfn caller() { allow(); }",
    ] {
        assert!(levels("a.rs", contents).is_empty(), "{contents}");
    }
}

#[test]
fn other_languages_have_no_lint_attributes() {
    for (path, contents) in [
        ("a.py", "@allow\ndef quiet():\n    pass\n"),
        ("a.ts", "@allow()\nclass Quiet {}\n"),
        ("a.go", "package a\n\nfunc allow() {}\n"),
    ] {
        assert!(levels(path, contents).is_empty(), "{path}");
    }
}
