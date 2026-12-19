use crate::config::{Rules, ScopedNamesRule, Severity};

pub(super) fn project_vocabulary(rules: &mut Rules) {
    rules
        .restricted_binding_name
        .get_or_insert_with(empty_names);
    rules.no_environment_literal.get_or_insert_with(empty_names);
    rules.forbidden_filename.get_or_insert_with(empty_names);
}

fn empty_names() -> ScopedNamesRule {
    ScopedNamesRule {
        severity: Severity::Error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
        names: Vec::new(),
    }
}
