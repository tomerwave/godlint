use crate::config::Rules;

use super::strict;

pub(super) fn enable(rules: &mut Rules) {
    rules.boolean_arguments.get_or_insert_with(strict);
    rules.line_length.get_or_insert_with(strict);
    rules.no_shellcheck_disable.get_or_insert_with(strict);
    rules.no_test_in_source.get_or_insert_with(strict);
    rules
        .workflow_condition_complexity
        .get_or_insert_with(strict);
    rules.workflow_line_length.get_or_insert_with(strict);
    rules
        .workflow_no_shellcheck_disable
        .get_or_insert_with(strict);
}
