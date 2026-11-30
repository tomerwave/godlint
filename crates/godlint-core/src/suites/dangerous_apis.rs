use crate::config::{
    DirectEnvironmentReadRule, NoDynamicExecutionRule, NoInsecureRandomRule, NoShellCommandRule,
    NoWeakHashRule, Rules, Severity, default_configuration_paths,
};

use super::strict;

pub(super) fn enable(rules: &mut Rules) {
    let error = Severity::Error;

    rules
        .no_dynamic_execution
        .get_or_insert(NoDynamicExecutionRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
        });
    rules.no_shell_command.get_or_insert(NoShellCommandRule {
        severity: error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
    });
    rules.no_opener_command.get_or_insert_with(strict);
    rules
        .no_insecure_random
        .get_or_insert(NoInsecureRandomRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
        });
    rules.no_weak_hash.get_or_insert(NoWeakHashRule {
        severity: error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
    });
    rules
        .direct_environment_read
        .get_or_insert_with(|| DirectEnvironmentReadRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: default_configuration_paths(),
        });
}
