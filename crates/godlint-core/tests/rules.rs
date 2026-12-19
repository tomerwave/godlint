#[path = "rules/support.rs"]
mod support;

#[path = "rules/bot_conditions.rs"]
mod bot_conditions;

#[path = "rules/branch_naming.rs"]
mod branch_naming;

#[path = "rules/accepted_adr_immutable.rs"]
mod accepted_adr_immutable;

#[path = "rules/accountable_suppression.rs"]
mod accountable_suppression;

#[path = "rules/cognitive_complexity.rs"]
mod cognitive_complexity;

#[path = "rules/condition_complexity.rs"]
mod condition_complexity;

#[path = "rules/decision_complexity.rs"]
mod decision_complexity;

#[path = "rules/dependency_boundary.rs"]
mod dependency_boundary;

#[path = "rules/direct_environment_read.rs"]
mod direct_environment_read;

#[path = "rules/errors.rs"]
mod errors;

#[path = "rules/empty_function.rs"]
mod empty_function;

#[path = "rules/empty_error_handler.rs"]
mod empty_error_handler;

#[path = "rules/explicit_timer_delay.rs"]
mod explicit_timer_delay;

#[path = "rules/no_control_flow_in_finally.rs"]
mod no_control_flow_in_finally;

#[path = "rules/silent_rejection.rs"]
mod silent_rejection;

#[path = "rules/redundant_catch_rethrow.rs"]
mod redundant_catch_rethrow;

#[path = "rules/no_committed_secret_file.rs"]
mod no_committed_secret_file;

#[path = "rules/no_commented_code.rs"]
mod no_commented_code;

#[path = "rules/no_duplicate_string.rs"]
mod no_duplicate_string;

#[path = "rules/no_environment_literal.rs"]
mod no_environment_literal;

#[path = "rules/filename_case.rs"]
mod filename_case;
#[path = "rules/forbidden_filename.rs"]
mod forbidden_filename;

#[path = "rules/file_size.rs"]
mod file_size;

#[path = "rules/forbidden_dependency.rs"]
mod forbidden_dependency;

#[path = "rules/function_nesting.rs"]
mod function_nesting;

#[path = "rules/function_size.rs"]
mod function_size;

#[path = "rules/function_statements.rs"]
mod function_statements;

#[path = "rules/module_independence.rs"]
mod module_independence;

#[path = "rules/no_comments.rs"]
mod no_comments;

#[path = "rules/no_insecure_random.rs"]
mod no_insecure_random;

#[path = "rules/assertion_required.rs"]
mod assertion_required;

#[path = "rules/no_empty_test.rs"]
mod no_empty_test;

#[path = "rules/no_focused_test.rs"]
mod no_focused_test;

#[path = "rules/no_production_log.rs"]
mod no_production_log;

#[path = "rules/no_network_in_unit_test.rs"]
mod no_network_in_unit_test;

#[path = "rules/network_timeout_required.rs"]
mod network_timeout_required;

#[path = "rules/pulumi_protect_stateful.rs"]
mod pulumi_protect_stateful;

#[path = "rules/pulumi_unchecked_config.rs"]
mod pulumi_unchecked_config;

#[path = "rules/no_randomness_without_seed.rs"]
mod no_randomness_without_seed;

#[path = "rules/frozen_lockfile_install.rs"]
mod frozen_lockfile_install;
#[path = "rules/lockfile_version_drift.rs"]
mod lockfile_version_drift;

#[path = "rules/exact_versions.rs"]
mod exact_versions;
#[path = "rules/no_inline_script.rs"]
mod no_inline_script;
#[path = "rules/no_internal_import.rs"]
mod no_internal_import;
#[path = "rules/no_monolithic_job.rs"]
mod no_monolithic_job;

#[path = "rules/no_opener_command.rs"]
mod no_opener_command;

#[path = "rules/no_shell_command.rs"]
mod no_shell_command;

#[path = "rules/no_silenced_failure.rs"]
mod no_silenced_failure;

#[path = "rules/no_test_helper_in_production.rs"]
mod no_test_helper_in_production;

#[path = "rules/no_skipped_test.rs"]
mod no_skipped_test;

#[path = "rules/no_sleep_in_test.rs"]
mod no_sleep_in_test;

#[path = "rules/no_weak_hash.rs"]
mod no_weak_hash;

#[path = "rules/no_dynamic_execution.rs"]
mod no_dynamic_execution;

#[path = "rules/parameter_count.rs"]
mod parameter_count;

#[path = "rules/explicit_workflow_permissions.rs"]
mod explicit_workflow_permissions;

#[path = "rules/secrets_inherit.rs"]
mod secrets_inherit;

#[path = "rules/stale_action_refs.rs"]
mod stale_action_refs;

#[path = "rules/overprovisioned_secrets.rs"]
mod overprovisioned_secrets;

#[path = "rules/hardcoded_container_credentials.rs"]
mod hardcoded_container_credentials;
#[path = "rules/unredacted_secrets.rs"]
mod unredacted_secrets;
#[path = "rules/untrusted_github_env.rs"]
mod untrusted_github_env;

#[path = "rules/no_workflow_comments.rs"]
mod no_workflow_comments;

#[path = "rules/pin_third_party_actions.rs"]
mod pin_third_party_actions;

#[path = "rules/registry.rs"]
mod registry;

#[path = "rules/return_count.rs"]
mod return_count;

#[path = "rules/restricted_import.rs"]
mod restricted_import;

#[path = "rules/restricted_binding_name.rs"]
mod restricted_binding_name;
#[path = "rules/restricted_call.rs"]
mod restricted_call;

#[path = "rules/todo_requires_reference.rs"]
mod todo_requires_reference;

#[path = "rules/no_lint_suppression.rs"]
mod no_lint_suppression;

#[path = "rules/template_injection.rs"]
mod template_injection;

#[path = "rules/unused_suppression.rs"]
mod unused_suppression;

#[path = "rules/workflow_condition_complexity.rs"]
mod workflow_condition_complexity;

#[path = "rules/boolean_arguments.rs"]
mod boolean_arguments;

#[path = "rules/line_length.rs"]
mod line_length;

#[path = "rules/workflow_line_length.rs"]
mod workflow_line_length;

#[path = "rules/no_shellcheck_disable.rs"]
mod no_shellcheck_disable;

#[path = "rules/workflow_no_shellcheck_disable.rs"]
mod workflow_no_shellcheck_disable;

#[path = "rules/no_test_in_source.rs"]
mod no_test_in_source;

#[path = "rules/reexports_only.rs"]
mod reexports_only;
