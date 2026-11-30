use crate::{
    analyzers::SourceFacts,
    config::{Config, NoShellCommandRule, Severity},
    facts::CallFact,
    rules::{
        Finding, Reporting, Rule, Violation,
        catalogue::{Catalogue, spelled},
        collect_ranged,
        process::{basename, reaches_the_module, receiver_and_member},
        when_configured,
    },
    source::{Dialect, Language},
};

const SHELLING: Catalogue = Catalogue(&[
    ("os.system", Dialect::Python),
    ("os.popen", Dialect::Python),
    ("commands.getoutput", Dialect::Python),
    ("commands.getstatusoutput", Dialect::Python),
]);

const IMPORTED: Catalogue = Catalogue(&[
    ("exec", Dialect::JavaScript),
    ("execSync", Dialect::JavaScript),
    ("system", Dialect::Python),
    ("popen", Dialect::Python),
    ("getoutput", Dialect::Python),
    ("getstatusoutput", Dialect::Python),
    ("Command", Dialect::Go),
    ("CommandContext", Dialect::Go),
]);

const SHELLS: [&str; 8] = [
    "sh",
    "bash",
    "zsh",
    "dash",
    "cmd",
    "cmd.exe",
    "powershell",
    "pwsh",
];

pub struct NoShellCommand;

impl Rule for NoShellCommand {
    const ID: &'static str = "security/no-shell-command";

    type Configuration = NoShellCommandRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_shell_command.as_ref(), |rule| {
        collect_ranged(
            facts,
            Reporting::of::<NoShellCommand>(rule),
            SourceFacts::calls,
            |call, source| shell_of(call, source).map(|shell| Violation::ShellCommand { shell }),
        )
    })
}

fn shell_of(call: &CallFact, facts: &SourceFacts) -> Option<String> {
    let name = spelled(call);
    let language = call.source().language();

    if let Some(value) = requested_shell(call) {
        return Some(format!("shell={value}"));
    }

    if SHELLING.speaks(language, &name) || shells_through_the_module(facts, language, &name) {
        return Some(name);
    }

    launched_shell(call, &name)
        .or_else(|| launched_go_shell(call, &name))
        .map(|program| format!("{name}(\"{program}\")"))
}

const TRUTHY: [&str; 2] = ["True", "1"];

fn requested_shell(call: &CallFact) -> Option<&str> {
    call.named("shell")
        .and_then(|argument| argument.literal.as_deref())
        .filter(|value| TRUTHY.contains(value))
}

fn launched_shell<'call>(call: &'call CallFact, name: &str) -> Option<&'call str> {
    name.ends_with("Command::new")
        .then(|| call.positional_literal(0))
        .flatten()
        .filter(|program| SHELLS.contains(&basename(program)))
}

fn launched_go_shell<'call>(call: &'call CallFact, name: &str) -> Option<&'call str> {
    (call.source().language() == Language::Go
        && matches!(
            name,
            "exec.Command" | "exec.CommandContext" | "os/exec.Command"
        ))
    .then(|| call.positional_literal(0))
    .flatten()
    .filter(|program| SHELLS.contains(&basename(program)))
}

fn shells_through_the_module(facts: &SourceFacts, language: Language, name: &str) -> bool {
    let (receiver, member) = receiver_and_member(name);

    IMPORTED.speaks(language, member) && reaches_the_module(facts, receiver, member)
}
