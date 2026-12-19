use super::{ConfigError, load};

#[test]
fn recommended_reserves_no_filenames() {
    let configuration = load("version: 1\nsuites: [recommended@1]\n")
        .unwrap_or_else(|error| panic!("loads suite: {error}"));
    assert!(
        configuration
            .rules
            .forbidden_filename
            .is_some_and(|rule| rule.names.is_empty())
    );
}

#[test]
fn forbidden_filenames_are_nonblank_basenames() {
    for name in ["", " ", "pkg/module.ts", "pkg\\module.ts"] {
        let result = load(&format!(
            "version: 1\nrules:\n  architecture/forbidden-filename:\n    severity: error\n    names: ['{name}']\n"
        ));
        assert!(matches!(result, Err(ConfigError::InvalidForbiddenFilename)));
    }
}

#[test]
fn forbidden_filename_path_filters_must_not_be_blank() {
    for key in ["only-in", "allow-in"] {
        let result = load(&format!(
            "version: 1\nrules:\n  architecture/forbidden-filename:\n    severity: error\n    {key}: [' ']\n"
        ));
        assert!(matches!(
            result,
            Err(ConfigError::BlankAllowIn {
                rule: "architecture/forbidden-filename"
            })
        ));
    }
}

#[test]
fn rejects_a_blank_environment_name() {
    let result = load(
        "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [staging, ' ']\n",
    );

    assert!(matches!(
        result,
        Err(ConfigError::BlankAllowIn {
            rule: "architecture/no-environment-literal"
        })
    ));
}

#[test]
fn rejects_a_blank_environment_literal_allow_in_path() {
    let result = load(
        "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [staging]\n    allow-in: ['']\n",
    );

    assert!(matches!(
        result,
        Err(ConfigError::BlankAllowIn {
            rule: "architecture/no-environment-literal"
        })
    ));
}

#[test]
fn accepts_environment_names() {
    let result = load(
        "version: 1\nrules:\n  architecture/no-environment-literal:\n    severity: error\n    names: [staging]\n    allow-in: [infra/**]\n",
    );

    assert!(result.is_ok());
}

#[test]
fn binding_policy_rejects_blank_names_and_paths() {
    for entry in [
        "names: ['']",
        "names: [' x']",
        "names: ['two words']",
        "only-in: [' ']",
        "allow-in: ['']",
    ] {
        let result = load(&format!(
            "version: 1\nrules:\n  style/restricted-binding-name:\n    severity: error\n    {entry}\n"
        ));
        assert!(result.is_err(), "{entry}");
    }
}
