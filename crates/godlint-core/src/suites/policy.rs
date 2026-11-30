use crate::config::{
    AccountableSuppressionRule, NoCommentsRule, NoLintSuppressionRule, Rules, Severity,
    TodoRequiresReferenceRule, UnusedSuppressionRule, default_markers, default_reference_prefixes,
};

pub(super) fn policy(rules: &mut Rules) {
    let error = Severity::Error;

    rules
        .todo_requires_reference
        .get_or_insert_with(|| TodoRequiresReferenceRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
            markers: default_markers(),
            reference_prefixes: default_reference_prefixes(),
        });
    rules.no_comments.get_or_insert(NoCommentsRule {
        severity: error,
        only_in: Vec::new(),
        allow_in: Vec::new(),
        allow_doc_comments: false,
    });
    rules
        .accountable_suppression
        .get_or_insert(AccountableSuppressionRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
            require_owner: true,
            require_expiry: true,
        });
    rules
        .unused_suppression
        .get_or_insert(UnusedSuppressionRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
        });
    rules
        .no_lint_suppression
        .get_or_insert(NoLintSuppressionRule {
            severity: error,
            only_in: Vec::new(),
            allow_in: Vec::new(),
            include_godlint: false,
        });
}
