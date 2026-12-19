use godlint_core::{
    config::Severity,
    rules::{
        Rule, Violation,
        reexports_only::{self, ReexportsOnly},
    },
};

use super::support::{facts, rule_findings};

const TARGETS: &str = r#"
version: 1
rules:
  architecture/reexports-only:
    severity: warning
    entry-points: ["**/entry.*"]
    only-in: ["src/**", "legacy/**"]
    allow-in: ["legacy/**"]
"#;

#[test]
fn only_direct_reexports_are_allowed() {
    for source in [
        "export * from './items';",
        "export { item as default } from './items';",
        "export * as store from './store';",
        "export type * from './items';",
        "export type { Item } from './types';",
        "export { type Item, item } from './items';",
        "export { default as item } from './item';",
        "const invalid = ;",
        "/* public */; // nothing local\n",
        "",
    ] {
        assert!(
            rule_findings(reexports_only::evaluate, "src/entry.ts", source, TARGETS).is_empty(),
            "{source}"
        );
    }
}

#[test]
fn reports_the_first_local_statement_in_each_file() {
    for (path, code) in [
        ("src/entry.js", "export const value = 1;"),
        ("src/entry.mjs", "export default 2;"),
        ("src/entry.js", "import './setup';"),
        ("src/entry.js", "import { x } from './x'; export { x };"),
        ("src/entry.js", "register();"),
        ("src/entry.js", "module.exports = require('thing');"),
        ("src/entry.ts", "export type Item = string;"),
        ("src/entry.ts", "export interface Options {}"),
        ("src/entry.ts", "export { local };"),
        ("src/entry.ts", "export = local;"),
        ("src/entry.ts", "export function get() { return 1; }"),
        ("src/entry.tsx", "export default () => <div/>;"),
    ] {
        let source = format!("// first\nexport * from './other';\n  {code}\nregister();");
        let found = rule_findings(reexports_only::evaluate, path, &source, TARGETS);
        let [finding] = &found[..] else {
            panic!("{path} {source}: {found:?}")
        };
        assert_eq!(finding.rule_id, ReexportsOnly::ID);
        assert_eq!(finding.severity, Severity::Warning);
        assert_eq!(finding.violation, Violation::LocalStatement);
        assert_eq!((finding.line, finding.column), (3, 3));
    }
}

#[test]
fn no_implicit_scope_or_other_dialects() {
    for config in [
        "version: 1\n",
        "version: 1\nsuites: [recommended@1]\n",
        "version: 1\nrules:\n  architecture/reexports-only:\n    severity: error\n",
    ] {
        assert!(
            rule_findings(reexports_only::evaluate, "src/entry.js", "run();", config).is_empty()
        );
    }
    for path in ["src/index.ts", "legacy/entry.js", "other/entry.js"] {
        assert!(rule_findings(reexports_only::evaluate, path, "run();", TARGETS).is_empty());
    }
    for (path, code) in [
        ("src/entry.rs", "pub const DATA: i32 = 3;"),
        ("src/entry.py", "data = 3"),
        ("src/entry.go", "package main\nvar data = 3"),
    ] {
        assert_eq!(facts(path, code).first_local_statement(), None);
    }
}

#[test]
fn directives_end_at_the_first_non_directive_statement() {
    for path in ["src/entry.js", "src/entry.ts"] {
        let prologue = "#!/usr/bin/env node\n/* public */ 'use strict';\n\"use client\";\n";
        let valid = format!("{prologue}export * from './items';");
        assert!(rule_findings(reexports_only::evaluate, path, &valid, TARGETS).is_empty());
        for statement in [
            "'later';",
            "'not a directive' + value;",
            "run();",
            "`template`;",
        ] {
            let code = format!("{valid}\n{statement}");
            let found = rule_findings(reexports_only::evaluate, path, &code, TARGETS);
            assert_eq!(found.first().map(|finding| finding.line), Some(5), "{code}");
        }
        for statement in ["'not a directive' + value;", "`template`;", "('quoted');"] {
            let code = format!("{prologue}{statement}");
            let found = rule_findings(reexports_only::evaluate, path, &code, TARGETS);
            assert_eq!(found.first().map(|finding| finding.line), Some(4), "{code}");
        }
    }
}
