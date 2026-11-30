use crate::config::{NoEnvironmentLiteralRule, Rules, Severity};

pub(super) fn project_vocabulary(rules: &mut Rules) {
    rules
        .no_environment_literal
        .get_or_insert(NoEnvironmentLiteralRule {
            severity: Severity::Error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
            names: Vec::new(),
        });
}
