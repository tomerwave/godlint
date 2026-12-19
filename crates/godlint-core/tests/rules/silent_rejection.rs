use super::support::rule_violations;
use godlint_core::rules::{Violation, silent_rejection};

const POLICY: &str = "version: 1
rules:
  reliability/silent-rejection:
    severity: warning
    only-in: ['src/**']
    allow-in: ['src/cache.ts']
";

fn findings(path: &str, text: &str) -> Vec<Violation> {
    rule_violations(silent_rejection::evaluate, path, text, POLICY)
}

#[test]
fn reports_direct_rejection_callbacks() {
    for code in [
        "load().catch(() => {});",
        "task.catch(() => { /* ignored */ });",
        "task.catch(() => undefined);",
        "task.catch(function () { return; });",
        "task.then(read, () => null);",
        "task.then(read, /* fallback */ async () => [/* empty */]);",
        "task.then(read, function (err) { return /* no rows */ []; });",
        "task.then(undefined, e => { return null });",
    ] {
        for path in ["src/app.js", "src/app.ts"] {
            assert_eq!(
                findings(path, code),
                [Violation::SilentRejection],
                "{path}: {code}"
            );
        }
    }
}

#[test]
fn ignores_other_calls_and_recovery() {
    for code in [
        "task.then(() => [], recover);",
        "task.catch(report, () => null);",
        "task.finally(() => []);",
        "task.catch(report);",
        "task.then(...args, () => null);",
        "task.catch(err => { report(err); return []; });",
        "task.catch(err => { return null; cleanup(); });",
        "task.then(read, err => { throw err; });",
        "task.catch(() => [,]);",
        "task.catch(() => [value]);",
        "task.catch(() => fallback());",
        "task.catch(() => { return fallback(); });",
        "task.catch(() => { return [log()]; });",
        "task['catch'](() => []);",
        "new Task.catch(() => null);",
        "then(fetch, () => null);",
        "const recover = () => []; task.catch(recover);",
    ] {
        assert!(findings("src/service.ts", code).is_empty(), "{code}");
    }
}

#[test]
fn respects_paths_and_exemptions() {
    let code = "load().catch(() => null);";
    assert!(findings("src/cache.ts", code).is_empty());
    assert!(findings("outside.ts", code).is_empty());
    let unscoped = POLICY.replace("['src/**']", "[]");
    assert_eq!(
        rule_violations(silent_rejection::evaluate, "outside.ts", code, &unscoped),
        [Violation::SilentRejection],
    );
    let absent = "version: 1\n";
    assert!(rule_violations(silent_rejection::evaluate, "src/app.ts", code, absent).is_empty());
}
