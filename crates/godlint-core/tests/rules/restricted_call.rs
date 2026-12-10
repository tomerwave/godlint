use godlint_core::rules::{Violation, restricted_call};

use super::support::rule_violations;

fn violations(path: &str, source: &str, configuration: &str) -> Vec<Violation> {
    rule_violations(restricted_call::evaluate, path, source, configuration)
}

#[test]
fn restricts_default_process_exits_in_every_supported_language() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n"
    );

    assert_eq!(
        violations("src/exit.ts", "process.exit(1);", configuration).len(),
        1
    );
    assert_eq!(
        violations("src/exit.py", "sys.exit(1)", configuration).len(),
        1
    );
    assert_eq!(
        violations(
            "src/exit.rs",
            "fn main() {\n    std::process::exit(1);\n}",
            configuration
        )
        .len(),
        1
    );
}

#[test]
fn permits_calls_that_are_not_default_restrictions() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n"
    );

    assert!(
        violations(
            "src/output.rs",
            "fn main() { println!(\"ok\"); }",
            configuration
        )
        .is_empty()
    );
}

#[test]
fn restricts_configured_calls_outside_their_boundary() {
    let configuration = "version: 1\nrules:\n  architecture/restricted-call:\n    severity: error\n    calls:\n      - name: loadConfig\n        allow-in:\n          - '**/config.*'\n";

    assert_eq!(
        violations("src/service.ts", "loadConfig();", configuration).len(),
        1
    );
    assert!(violations("src/config.ts", "loadConfig();", configuration).is_empty());
}

#[test]
fn can_disable_default_restrictions() {
    let configuration = "version: 1\nrules:\n  architecture/restricted-call:\n    severity: off\n";

    assert!(violations("src/exit.ts", "process.exit(1);", configuration).is_empty());
}

#[test]
fn stays_silent_until_a_repository_asks_for_it() {
    assert!(
        violations(
            "src/example.py",
            "def render(rows):\n    print(rows)\n",
            "version: 1\n"
        )
        .is_empty(),
        "a rule absent from configuration must do nothing, whatever its defaults"
    );
}

#[test]
fn an_allow_in_entry_scopes_a_default_restriction() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: console.log\n",
        "        allow-in:\n",
        "          - logger.ts\n"
    );

    assert!(
        violations(
            "logger.ts",
            "export function log(m: string): void {\n  console.log(m);\n}\n",
            configuration
        )
        .is_empty(),
        "naming a built-in restriction must let its allow-in boundary apply"
    );
    assert_eq!(
        violations(
            "service.ts",
            "export function go(): void {\n  console.log(\"x\");\n}\n",
            configuration
        )
        .len(),
        1,
        "the same restriction still applies outside its allow-in boundary"
    );
}

#[test]
fn a_function_is_not_the_macro_that_shares_its_name() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: \"dbg!\"\n"
    );
    let source = concat!(
        "fn dbg(value: u32) -> u32 {\n",
        "    value\n",
        "}\n",
        "\n",
        "pub fn run() -> u32 {\n",
        "    dbg(1)\n",
        "}\n"
    );

    assert!(
        violations("src/example.rs", source, configuration).is_empty(),
        "a function named dbg is not the dbg! macro"
    );
    assert_eq!(
        violations(
            "src/macro.rs",
            "pub fn run() -> u32 {\n    dbg!(2)\n}\n",
            configuration
        )
        .len(),
        1,
        "the macro is still restricted"
    );
}

#[test]
fn a_configured_name_keeps_the_macro_distinction() {
    let source = concat!(
        "fn dbg(value: u32) -> u32 {\n",
        "    value\n",
        "}\n",
        "\n",
        "pub fn run(v: u32) -> u32 {\n",
        "    dbg(v);\n",
        "    dbg!(v)\n",
        "}\n"
    );
    let allows_macro = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: \"dbg!\"\n",
        "        allow-in:\n",
        "          - src/example.rs\n"
    );

    assert!(
        violations("src/example.rs", source, allows_macro).is_empty(),
        "naming the macro with its ! scopes the macro and leaves a function alone"
    );

    let restricts_function = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: dbg\n"
    );

    assert_eq!(
        violations("src/example.rs", source, restricts_function).len(),
        1,
        "naming the function restricts it and leaves the macro alone"
    );
}

#[test]
fn naming_a_built_in_scopes_it_to_the_language_that_defines_it() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: sys.exit\n",
        "        allow-in:\n",
        "          - entrypoints/**\n"
    );

    assert_eq!(
        violations("svc.py", "def stop():\n    sys.exit(1)\n", configuration).len(),
        1,
        "Python sys.exit is restricted outside its boundary"
    );
    assert!(
        violations(
            "entrypoints/ok.py",
            "def stop():\n    sys.exit(1)\n",
            configuration
        )
        .is_empty(),
        "and allowed inside it"
    );
    assert!(
        violations("widget.ts", "sys.exit(1);\n", configuration).is_empty(),
        "scoping Python's built-in must not restrict a call spelled the same in TypeScript"
    );
}

#[test]
fn a_name_that_is_not_a_built_in_applies_to_every_language() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: loadConfig\n",
        "        allow-in:\n",
        "          - config/**\n"
    );

    for (path, source) in [
        ("svc.ts", "export function b(){ return loadConfig(); }\n"),
        ("svc.py", "def c():\n    return loadConfig()\n"),
        ("svc.rs", "pub fn d() -> u32 { loadConfig() }\n"),
    ] {
        assert_eq!(
            violations(path, source, configuration).len(),
            1,
            "{path}: a callee the project names is restricted wherever it is called"
        );
    }
}

#[test]
fn a_reason_tells_the_reader_what_to_call_instead() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date.now\n",
        "        reason: Read the clock through ServerClock::now().\n"
    );

    let reported = violations("src/clock.ts", "const a = Date.now();\n", configuration);

    assert_eq!(
        reported.first().map(ToString::to_string),
        Some(
            "Date.now is restricted by project policy. Read the clock through ServerClock::now()."
                .to_owned()
        ),
        "the failure names the call to use instead of the one it refuses"
    );
}

#[test]
fn a_restriction_without_a_reason_says_only_that_it_is_restricted() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date.now\n"
    );

    let reported = violations("src/clock.ts", "const a = Date.now();\n", configuration);

    assert_eq!(
        reported.first().map(ToString::to_string),
        Some("Date.now is restricted by project policy.".to_owned()),
        "reason is optional and absent it changes no message"
    );
}

#[test]
fn an_only_in_entry_restricts_a_call_in_one_tree_and_nowhere_else() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date.now\n",
        "        only-in:\n",
        "          - apps/**\n"
    );

    assert_eq!(
        violations(
            "apps/web/clock.ts",
            "const a = Date.now();\n",
            configuration
        )
        .len(),
        1,
        "a call the project restricts inside apps is reported there"
    );
    assert!(
        violations(
            "services/api/clock.ts",
            "const a = Date.now();\n",
            configuration
        )
        .is_empty(),
        "and the same call outside only-in is left alone"
    );
}

#[test]
fn an_allow_in_entry_carves_an_exception_out_of_only_in() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date.now\n",
        "        only-in:\n",
        "          - apps/**\n",
        "        allow-in:\n",
        "          - apps/web/clock.ts\n"
    );

    assert!(
        violations(
            "apps/web/clock.ts",
            "const a = Date.now();\n",
            configuration
        )
        .is_empty(),
        "the narrower of the two decides"
    );
    assert_eq!(
        violations("apps/web/page.ts", "const a = Date.now();\n", configuration).len(),
        1,
        "and the rest of only-in still reports"
    );
}

#[test]
fn without_arguments_restricts_the_bare_call_and_leaves_the_parsing_one_alone() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date\n",
        "        without-arguments: true\n"
    );

    assert_eq!(
        violations("src/clock.ts", "const now = new Date();\n", configuration).len(),
        1,
        "reading the machine's own clock is the restricted shape"
    );
    assert!(
        violations(
            "src/clock.ts",
            "const at = new Date(reading.observedAt);\n",
            configuration
        )
        .is_empty(),
        "parsing a timestamp someone else issued is a different call"
    );
}

#[test]
fn a_restriction_without_the_shape_reports_every_call() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: Date\n"
    );

    assert_eq!(
        violations(
            "src/clock.ts",
            "const now = new Date();\nconst at = new Date(input);\n",
            configuration
        )
        .len(),
        2,
        "without-arguments is opt-in, and absent it restricts every argument list"
    );
}

#[test]
fn without_arguments_reads_the_argument_list_outside_javascript() {
    let configuration = concat!(
        "version: 1\n",
        "rules:\n",
        "  architecture/restricted-call:\n",
        "    severity: error\n",
        "    calls:\n",
        "      - name: now\n",
        "        without-arguments: true\n"
    );

    assert_eq!(
        violations("src/clock.py", "stamp = now()\n", configuration).len(),
        1,
        "a bare call is restricted"
    );
    assert!(
        violations("src/clock.py", "stamp = now(offset)\n", configuration).is_empty(),
        "and one that takes an argument is not"
    );
}
