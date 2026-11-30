use crate::{
    analyzers::SourceFacts,
    config::{Config, NoProductionLogRule, Severity},
    facts::{CallArgument, CallFact},
    rules::{
        Finding, Reporting, Rule, Violation,
        catalogue::spelled,
        collect_ranged,
        process::{basename, reaches_the_module, receiver_and_member},
        when_configured,
    },
    source::{Dialect, Language},
};

#[derive(Clone, Copy)]
enum Form {
    Program,
    ProgramThenArray,
    ArgumentVector,
    ShellString,
    Variadic { skip: usize },
}

const DIRECT: &[(&str, Dialect, Form)] = &[
    ("Bun.spawn", Dialect::JavaScript, Form::ArgumentVector),
    ("Bun.spawnSync", Dialect::JavaScript, Form::ArgumentVector),
    ("subprocess.run", Dialect::Python, Form::ArgumentVector),
    ("subprocess.call", Dialect::Python, Form::ArgumentVector),
    (
        "subprocess.check_call",
        Dialect::Python,
        Form::ArgumentVector,
    ),
    (
        "subprocess.check_output",
        Dialect::Python,
        Form::ArgumentVector,
    ),
    ("subprocess.Popen", Dialect::Python, Form::ArgumentVector),
    ("subprocess.getoutput", Dialect::Python, Form::ShellString),
    (
        "subprocess.getstatusoutput",
        Dialect::Python,
        Form::ShellString,
    ),
    ("os.system", Dialect::Python, Form::ShellString),
    ("os.popen", Dialect::Python, Form::ShellString),
    ("exec.Command", Dialect::Go, Form::Variadic { skip: 0 }),
    ("os/exec.Command", Dialect::Go, Form::Variadic { skip: 0 }),
    (
        "exec.CommandContext",
        Dialect::Go,
        Form::Variadic { skip: 1 },
    ),
];

const THROUGH_THE_MODULE: &[(&str, Dialect, Form)] = &[
    ("spawn", Dialect::JavaScript, Form::ProgramThenArray),
    ("spawnSync", Dialect::JavaScript, Form::ProgramThenArray),
    ("execFile", Dialect::JavaScript, Form::ProgramThenArray),
    ("execFileSync", Dialect::JavaScript, Form::ProgramThenArray),
    ("exec", Dialect::JavaScript, Form::ShellString),
    ("execSync", Dialect::JavaScript, Form::ShellString),
    ("run", Dialect::Python, Form::ArgumentVector),
    ("call", Dialect::Python, Form::ArgumentVector),
    ("check_call", Dialect::Python, Form::ArgumentVector),
    ("check_output", Dialect::Python, Form::ArgumentVector),
    ("Popen", Dialect::Python, Form::ArgumentVector),
    ("system", Dialect::Python, Form::ShellString),
    ("popen", Dialect::Python, Form::ShellString),
];

const OPENERS: [&str; 7] = [
    "open",
    "xdg-open",
    "gnome-open",
    "kde-open",
    "wslview",
    "explorer",
    "start",
];

const QUALIFIED: [(&str, &[&str]); 3] = [
    ("gio", &["open"]),
    ("rundll32", &["url.dll"]),
    ("cmd", &["/c", "start"]),
];

pub struct NoOpenerCommand;

impl Rule for NoOpenerCommand {
    const ID: &'static str = "architecture/no-opener-command";

    type Configuration = NoProductionLogRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.no_opener_command.as_ref(), |rule| {
        collect_ranged(
            facts,
            Reporting::of::<NoOpenerCommand>(rule),
            SourceFacts::calls,
            |call, source| {
                launched_opener(call, source).map(|opener| Violation::OpenerCommand { opener })
            },
        )
    })
}

fn launched_opener(call: &CallFact, facts: &SourceFacts) -> Option<String> {
    let name = spelled(call);
    let form = form_of(facts, call.source().language(), &name)?;

    opener(&command_words(call, form))
}

fn form_of(facts: &SourceFacts, language: Language, name: &str) -> Option<Form> {
    if language == Language::Rust {
        return name.ends_with("Command::new").then_some(Form::Program);
    }

    let dialect = language.dialect();

    if let Some(form) = listed(DIRECT, dialect, name) {
        return Some(form);
    }

    let (receiver, member) = receiver_and_member(name);

    listed(THROUGH_THE_MODULE, dialect, member)
        .filter(|_| reaches_the_module(facts, receiver, member))
}

fn listed(table: &[(&str, Dialect, Form)], dialect: Dialect, name: &str) -> Option<Form> {
    table
        .iter()
        .find(|(entry, spoken, _)| *entry == name && *spoken == dialect)
        .map(|(_, _, form)| *form)
}

fn command_words(call: &CallFact, form: Form) -> Vec<Option<String>> {
    match form {
        Form::Program => vec![literal(call.positional(0))],
        Form::ProgramThenArray => {
            let mut words = vec![literal(call.positional(0))];
            words.extend(elements(call.positional(1)));
            words
        }
        Form::ArgumentVector => {
            let argument = call.positional(0).or_else(|| call.named("args"));
            argument
                .and_then(|argument| argument.elements.as_deref())
                .map_or_else(
                    || shell_words(argument),
                    |items| items.iter().map(Some).map(literal).collect(),
                )
        }
        Form::ShellString => shell_words(call.positional(0)),
        Form::Variadic { skip } => call
            .arguments()
            .iter()
            .skip(skip)
            .map(Some)
            .map(literal)
            .collect(),
    }
}

fn literal(argument: Option<&CallArgument>) -> Option<String> {
    argument.and_then(|argument| argument.literal.clone())
}

fn elements(argument: Option<&CallArgument>) -> Vec<Option<String>> {
    argument
        .and_then(|argument| argument.elements.as_deref())
        .unwrap_or_default()
        .iter()
        .map(Some)
        .map(literal)
        .collect()
}

fn shell_words(argument: Option<&CallArgument>) -> Vec<Option<String>> {
    literal(argument)
        .unwrap_or_default()
        .split_whitespace()
        .map(|word| Some(word.to_owned()))
        .collect()
}

fn opener(words: &[Option<String>]) -> Option<String> {
    let lowered: Vec<String> = words
        .iter()
        .map(|word| word.as_deref().unwrap_or_default().to_ascii_lowercase())
        .collect();
    let (program, rest) = lowered.split_first()?;
    let program = normalized(program);

    if OPENERS.contains(&program.as_str()) {
        return Some(program);
    }

    QUALIFIED
        .iter()
        .find(|(name, required)| *name == program && qualifies(rest, required))
        .map(|(name, required)| format!("{name} {}", required.join(" ")))
}

fn qualifies(rest: &[String], required: &[&str]) -> bool {
    required.len() <= rest.len()
        && required
            .iter()
            .zip(rest)
            .all(|(required, word)| word.split(',').next() == Some(*required))
}

fn normalized(program: &str) -> String {
    let name = basename(program);

    name.strip_suffix(".exe").unwrap_or(name).to_owned()
}
