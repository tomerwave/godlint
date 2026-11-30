use crate::{analyzers::SourceFacts, facts::CallFact};

const PROCESS_MODULES: [&str; 6] = [
    "child_process",
    "node:child_process",
    "os",
    "commands",
    "subprocess",
    "os/exec",
];

const MODULE_RECEIVERS: [&str; 2] = ["child_process", "childProcess"];

const ALIAS_RECEIVERS: [&str; 1] = ["cp"];

pub(super) fn receiver_and_member(name: &str) -> (&str, &str) {
    name.split_once('.').unwrap_or(("", name))
}

pub(super) fn reaches_the_module(facts: &SourceFacts, receiver: &str, member: &str) -> bool {
    if MODULE_RECEIVERS.contains(&receiver) {
        return true;
    }

    (receiver.is_empty() || ALIAS_RECEIVERS.contains(&receiver))
        && !declares_its_own(facts, member)
        && imports_a_process_module(facts)
}

pub(super) fn basename(program: &str) -> &str {
    program.rsplit(['/', '\\']).next().unwrap_or(program)
}

fn declares_its_own(facts: &SourceFacts, name: &str) -> bool {
    facts
        .functions()
        .iter()
        .any(|function| function.name() == Some(name))
}

fn is_process_module(module: &str) -> bool {
    PROCESS_MODULES.contains(&module)
}

fn imports_a_process_module(facts: &SourceFacts) -> bool {
    facts
        .imports()
        .iter()
        .any(|import| is_process_module(import.module()))
        || facts.calls().iter().any(is_process_require)
}

fn is_process_require(call: &CallFact) -> bool {
    call.callee() == "require" && call.positional_literal(0).is_some_and(is_process_module)
}
