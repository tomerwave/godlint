use godlint_core::{
    config::Severity,
    rules::{
        Rule, Violation,
        restricted_binding_name::{self, RestrictedBindingName},
    },
};

use super::support::{rule_findings, rule_violations};

const ENABLED: &str = "version: 1\nrules:\n  style/restricted-binding-name:\n    severity: warning\n    names: [tmp, x]\n";

#[test]
fn reports_each_identifier_once_at_its_declaration() {
    assert_eq!(RestrictedBindingName::ID, "style/restricted-binding-name");
    for path in ["input.js", "input.jsx", "input.ts", "input.tsx"] {
        let findings = rule_findings(
            restricted_binding_name::evaluate,
            path,
            "const tmp = xs.map(x => x.id);",
            ENABLED,
        );
        let positions: Vec<_> = findings
            .iter()
            .map(|item| (item.line, item.column))
            .collect();
        assert_eq!(positions, [(1, 7), (1, 20)], "{path}");
        assert_eq!(findings[0].severity, Severity::Warning);
        assert_eq!(
            findings[1].violation,
            Violation::RestrictedBindingName {
                name: "x".to_owned()
            }
        );
    }
}

#[test]
fn handles_parameters_of_executable_functions() {
    for path in ["input.js", "input.ts"] {
        for source in [
            "function f(x) {}",
            "function* f(...x) {}",
            "const f = function(x = 1) {};",
            "class A { f(x) {} }",
            "const f = (x) => x.id;",
            "function f() { let x; }",
            "var tmp = 1;",
            "const f = tmp => tmp;",
        ] {
            assert_eq!(
                rule_violations(restricted_binding_name::evaluate, path, source, ENABLED).len(),
                1,
                "{path} {source}"
            );
        }
    }
}

#[test]
fn skips_non_bindings_and_distinct_declarations() {
    for source in [
        "const TMP = { x: 3 };",
        "const longer_tmp = 'x';",
        "const f = (item = tmp) => x;",
        "const {x} = input;",
        "function f({x}, [tmp]) {}",
        "const f = (item: number) => x;",
        "function x() {}",
        "class A { constructor(private x: number) {} }",
        "type Mapper = (x: string) => number;",
        "for (let x = 0; x < 3; x++) draw(x);",
        "export const tmp = 5;",
        "declare const tmp: number;",
        "const read = (arg: string): number => x;",
        "const fields = {x: 'tmp'};",
    ] {
        assert!(
            rule_violations(
                restricted_binding_name::evaluate,
                "example.ts",
                source,
                ENABLED
            )
            .is_empty(),
            "{source}"
        );
    }
}

#[test]
fn names_are_opt_in_and_scoped() {
    let scoped = format!("{ENABLED}    only-in: [src/**]\n    allow-in: [src/math/**]\n");
    for (path, cfg) in [
        ("src/file.ts", "version: 1\n"),
        ("src/file.ts", "version: 1\nsuites: [recommended@1]\n"),
        (
            "src/file.ts",
            "version: 1\nrules:\n  style/restricted-binding-name:\n    severity: error\n",
        ),
        ("src/math/file.ts", scoped.as_str()),
        ("test/file.ts", scoped.as_str()),
    ] {
        assert!(
            rule_violations(restricted_binding_name::evaluate, path, "let x = 1;", cfg).is_empty()
        );
    }
    assert_eq!(
        rule_violations(
            restricted_binding_name::evaluate,
            "src/file.ts",
            "let x = 1;",
            &scoped
        )
        .len(),
        1
    );
}
