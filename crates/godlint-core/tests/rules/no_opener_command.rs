use godlint_core::rules::{Violation, no_opener_command};

use super::support::rule_violations;

const ENABLED: &str =
    "version: 1\nrules:\n  architecture/no-opener-command:\n    severity: error\n";

fn reported(path: &str, source: &str) -> Vec<Violation> {
    rule_violations(no_opener_command::evaluate, path, source, ENABLED)
}

fn opener(path: &str, source: &str) -> String {
    match reported(path, source).as_slice() {
        [Violation::OpenerCommand { opener }] => opener.clone(),
        other => panic!("expected one opener in {path}: {source}, got {other:?}"),
    }
}

fn assert_silent(path: &str, source: &str) {
    assert!(
        reported(path, source).is_empty(),
        "{path} should be silent: {source}"
    );
}

#[test]
fn reports_each_opener_program_by_basename() {
    for (program, expected) in [
        ("open", "open"),
        ("xdg-open", "xdg-open"),
        ("gnome-open", "gnome-open"),
        ("kde-open", "kde-open"),
        ("wslview", "wslview"),
        ("explorer", "explorer"),
        ("start", "start"),
        ("/usr/bin/xdg-open", "xdg-open"),
        ("C:\\Windows\\Explorer.EXE", "explorer"),
    ] {
        let source = format!("fn a(u: &str) {{ Command::new(r\"{program}\").arg(u); }}");

        assert_eq!(opener("src/a.rs", &source), expected, "{program}");
    }
}

#[test]
fn reads_a_rust_command_by_any_path() {
    assert_eq!(
        opener(
            "src/a.rs",
            "fn a(u: &str) { tokio::process::Command::new(\"open\"); }"
        ),
        "open"
    );
    assert_silent("src/a.rs", "fn a() { Command::new(\"git\"); }");
    assert_silent("src/a.rs", "fn a(p: &str) { Command::new(p); }");
    assert_silent(
        "src/a.rs",
        "fn a() { Command::new(\"cmd\").args([\"/C\", \"start\"]); }",
    );
    assert_silent("src/a.rs", "fn a() { open(\"x\"); File::open(\"x\"); }");
}

#[test]
fn needs_the_subcommand_that_makes_a_program_an_opener() {
    assert_eq!(
        opener(
            "a.go",
            "package a\nfunc a(u string) { exec.Command(\"gio\", \"open\", u) }"
        ),
        "gio open"
    );
    assert_eq!(
        opener(
            "a.go",
            "package a\nfunc a(u string) { exec.Command(\"rundll32.exe\", \"URL.DLL,FileProtocolHandler\", u) }"
        ),
        "rundll32 url.dll"
    );
    assert_eq!(
        opener(
            "a.go",
            "package a\nfunc a(u string) { exec.Command(\"cmd.exe\", \"/C\", \"START\", u) }"
        ),
        "cmd /c start"
    );
    assert_silent(
        "a.go",
        "package a\nfunc a(u string) { exec.Command(\"gio\", \"info\", u) }",
    );
    assert_silent(
        "a.go",
        "package a\nfunc a() { exec.Command(\"rundll32\", \"shell32.dll,Control\") }",
    );
    assert_silent(
        "a.go",
        "package a\nfunc a() { exec.Command(\"cmd\", \"/c\", \"dir\") }",
    );
    assert_silent(
        "a.go",
        "package a\nfunc a() { exec.Command(\"cmd\", \"/k\", \"start\") }",
    );
    assert_silent("a.go", "package a\nfunc a() { exec.Command(\"cmd\") }");
    assert_silent("a.go", "package a\nfunc a() { exec.Command(\"gio\") }");
}

#[test]
fn reads_each_go_launcher() {
    for callee in ["exec.Command", "os/exec.Command"] {
        let source = format!("package a\nfunc a(u string) {{ {callee}(\"xdg-open\", u) }}");

        assert_eq!(opener("a.go", &source), "xdg-open", "{callee}");
    }
    assert_eq!(
        opener(
            "a.go",
            "package a\nfunc a(c context.Context, u string) { exec.CommandContext(c, \"open\", u) }"
        ),
        "open"
    );
    assert_silent(
        "a.go",
        "package a\nfunc a(u string) { exec.CommandContext(\"open\", u) }",
    );
    assert_silent("a.go", "package a\nfunc a(u string) { os.Open(u) }");
}

#[test]
fn reads_a_javascript_program_and_its_argument_array() {
    for launcher in ["spawn", "spawnSync", "execFile", "execFileSync"] {
        let source =
            format!("const cp = require(\"child_process\");\ncp.{launcher}(\"open\", [u]);");

        assert_eq!(opener("src/a.js", &source), "open", "{launcher}");
    }
    assert_eq!(
        opener(
            "src/a.ts",
            "child_process.execFile(\"cmd\", [\"/c\", \"start\", \"\", u]);"
        ),
        "cmd /c start"
    );
    assert_eq!(
        opener("src/a.ts", "childProcess.spawn(\"gio\", [\"open\", u]);"),
        "gio open"
    );
    assert_silent("src/a.ts", "childProcess.spawn(\"gio\", [...rest]);");
    assert_silent("src/a.ts", "childProcess.spawn(\"gio\", rest);");
    assert_silent("src/a.ts", "childProcess.spawn(program, [u]);");
}

#[test]
fn reads_a_javascript_shell_string() {
    for launcher in ["exec", "execSync"] {
        let source = format!(
            "import {{ {launcher} }} from \"node:child_process\";\n{launcher}(`xdg-open ${{u}}`);"
        );

        assert_eq!(opener("src/a.ts", &source), "xdg-open", "{launcher}");
    }
    assert_eq!(
        opener(
            "src/a.js",
            "child_process.exec(\"start \\\"\\\" https://x\");"
        ),
        "start"
    );
    assert_silent("src/a.js", "child_process.exec(\"open\" + u);");
    assert_silent("src/a.js", "child_process.exec(\"git open\");");
    assert_silent("src/a.js", "child_process.exec(\"\");");
}

#[test]
fn reads_a_bun_argument_vector() {
    assert_eq!(opener("src/a.ts", "Bun.spawn([\"open\", u]);"), "open");
    assert_eq!(
        opener("src/a.ts", "Bun.spawnSync([\"xdg-open\", u]);"),
        "xdg-open"
    );
    assert_silent("src/a.ts", "Bun.spawn([\"git\", \"status\"]);");
    assert_silent("src/a.ts", "Bun.spawn({ cmd: [\"open\", u] });");
    assert_silent("src/a.ts", "Deno.spawn([\"open\", u]);");
}

#[test]
fn corroborates_a_bare_or_aliased_javascript_launcher_with_the_import() {
    assert_silent("src/a.js", "spawn(\"open\", [u]);");
    assert_silent("src/a.js", "cp.spawn(\"open\", [u]);");
    assert_silent("src/a.js", "other.spawn(\"open\", [u]);");
    assert_eq!(
        opener(
            "src/a.js",
            "const { spawn } = require(\"child_process\");\nspawn(\"open\", [u]);"
        ),
        "open"
    );
    assert_silent(
        "src/a.js",
        "import { spawn as s } from \"node:child_process\";\nfunction spawn(p, a) { s(p, a); }\nspawn(\"open\", [u]);",
    );
}

#[test]
fn reads_a_python_argument_list_or_tuple() {
    for launcher in [
        "subprocess.run",
        "subprocess.call",
        "subprocess.check_call",
        "subprocess.check_output",
        "subprocess.Popen",
    ] {
        let list = format!("{launcher}(['open', u], check=True)");
        let tuple = format!("{launcher}(('xdg-open', u))");

        assert_eq!(opener("a.py", &list), "open", "{launcher}");
        assert_eq!(opener("a.py", &tuple), "xdg-open", "{launcher}");
    }
    assert_eq!(
        opener("a.py", "subprocess.run(args=['wslview', u])"),
        "wslview"
    );
    assert_eq!(opener("a.py", "subprocess.run('open')"), "open");
    assert_eq!(
        opener("a.py", "subprocess.run(f'start {u}', shell=True)"),
        "start"
    );
    assert_silent("a.py", "subprocess.run(['git', 'status'])");
    assert_silent("a.py", "subprocess.run([*opener, u])");
    assert_silent("a.py", "subprocess.run(command)");
    assert_silent("a.py", "subprocess.run(cwd='open')");
}

#[test]
fn reads_a_python_shell_string() {
    for launcher in [
        "os.system",
        "os.popen",
        "subprocess.getoutput",
        "subprocess.getstatusoutput",
    ] {
        let source = format!("{launcher}(f'open {{u}}')");

        assert_eq!(opener("a.py", &source), "open", "{launcher}");
    }
    assert_silent("a.py", "os.system('git status')");
}

#[test]
fn corroborates_a_bare_python_launcher_with_the_import() {
    assert_eq!(
        opener("a.py", "from subprocess import run\nrun(['open', u])"),
        "open"
    );
    assert_eq!(
        opener("a.py", "from os import system\nsystem('xdg-open x')"),
        "xdg-open"
    );
    assert_silent("a.py", "run(['open', u])");
    assert_silent(
        "a.py",
        "import subprocess\ndef run(args):\n    return args\nrun(['open', u])",
    );
}

#[test]
fn leaves_the_language_open_functions_alone() {
    assert!(
        reported(
            "a.py",
            "import os\nopen(path)\nwebbrowser.open(u)\nos.startfile(u)"
        )
        .is_empty()
    );
    assert!(
        reported(
            "src/a.js",
            "import fs from \"node:fs\";\nimport open from \"open\";\nfs.open(p, \"r\", cb);\nopen(u);"
        )
        .is_empty()
    );
}

#[test]
fn honours_allow_in() {
    let configuration = "version: 1\nrules:\n  architecture/no-opener-command:\n    severity: error\n    allow-in:\n      - tools/**\n";

    assert!(
        rule_violations(
            no_opener_command::evaluate,
            "tools/a.py",
            "subprocess.run(['open', u])",
            configuration
        )
        .is_empty()
    );
}
