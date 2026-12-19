use crate::config::{ReexportsOnlyRule, Rules, Severity};

use super::strict;

pub(super) fn enable(rules: &mut Rules) {
    rules.boolean_arguments.get_or_insert_with(strict);
    rules.line_length.get_or_insert_with(strict);
    rules.no_shellcheck_disable.get_or_insert_with(strict);
    rules.no_test_in_source.get_or_insert_with(strict);
    rules.reexports_only.get_or_insert(ReexportsOnlyRule {
        severity: Severity::Error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
        entry_points: Vec::new(),
    });
    rules
        .workflow_condition_complexity
        .get_or_insert_with(strict);
    rules.workflow_line_length.get_or_insert_with(strict);
    rules
        .workflow_no_shellcheck_disable
        .get_or_insert_with(strict);
}
