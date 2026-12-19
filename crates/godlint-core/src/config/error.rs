use std::{error::Error, fmt, path::PathBuf};

use crate::suites;

#[derive(Debug)]
pub enum ConfigError {
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: yaml_serde::Error,
    },
    UnsupportedVersion {
        version: u8,
    },
    InvalidComplexityLimit,
    UnusedSuppressionDefeated,
    InvalidTodoMarkers,
    InvalidTodoReferencePrefixes,
    UnknownSuite {
        name: String,
    },
    InvalidBindingName,
    InvalidRestrictedCallName,
    InvalidRestrictedImportName,
    InvalidLayerName,
    InvalidPackageName,
    InvalidForbiddenFilename,
    EmptyNamingScope {
        case: String,
    },
    DuplicatePackageName {
        name: String,
    },
    EmptyLayer {
        rule: &'static str,
        name: String,
    },
    DuplicateLayerName {
        rule: &'static str,
        name: String,
    },
    DuplicateRestrictedImportName {
        name: String,
    },
    DuplicateRestrictedCallName {
        name: String,
    },
    BlankAllowIn {
        rule: &'static str,
    },
    InvalidExclude {
        pattern: String,
    },
    InvalidBranchNaming,
    InvalidAcceptedAdrImmutable,
}

const UNUSED_SUPPRESSION_ALWAYS_ON: &str = "policy/unused-suppression cannot switch itself off: \
severity off, only-in and allow-in are rejected on this rule, because it reports the suppressions \
that silence nothing and a rule able to retire itself could retire every exemption it audits. Set \
warning rather than off to keep it reporting without failing the build. Excluding a path still \
takes it out of the scan, as it does for every rule.";

const COMPLEXITY_AT_LEAST_ONE: &str =
    "maintainability/decision-complexity max-complexity must be at least 1";

const TODO_MARKERS_REQUIRED: &str = "policy/todo-requires-reference markers must not be empty";

const TODO_PREFIXES_REQUIRED: &str =
    "policy/todo-requires-reference reference-prefixes must not be empty or numeric";

const CALL_NAME_REQUIRED: &str = "architecture/restricted-call call names must not be blank";

const LAYER_NAME_REQUIRED: &str = "architecture/dependency-boundary layer names must not be blank";

const PACKAGE_NAME_REQUIRED: &str = "security/forbidden-dependency package names must not be blank";

const LAYER_NEEDS_BOTH: &str =
    "must declare both the paths it contains and the modules that name it";

const LAYER_POSITION: &str = "more than once; one entry decides its position";

const SCOPE_NAMES_NOTHING: &str = "names no paths, so it applies to nothing";

const IMPORT_NAME_REQUIRED: &str = "architecture/restricted-import module names must not be blank";

const BRANCH_NAMING_INVALID: &str =
    "git/branch-naming types must not be empty or blank, and allow entries must not be blank";

const ACCEPTED_ADR_INVALID: &str = "git/accepted-adr-immutable directory must not be blank, and \
accepted and superseded must each name at least one status and no blank one";

const INVALID_BINDING: &str =
    "style/restricted-binding-name names must be nonempty and contain no whitespace";

const INVALID_FILENAME: &str =
    "architecture/forbidden-filename names must be nonblank filenames without path separators";

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Parse { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::UnsupportedVersion { version } => {
                write!(formatter, "unsupported configuration version: {version}")
            }
            Self::UnknownSuite { name } => unknown_suite(formatter, name),
            Self::DuplicateRestrictedCallName { name } => {
                duplicate(formatter, "architecture/restricted-call", name)
            }
            Self::BlankAllowIn { rule } => {
                write!(formatter, "{rule} entries must not be blank")
            }
            Self::InvalidExclude { pattern } => {
                write!(formatter, "exclude pattern must not be blank: {pattern:?}")
            }
            Self::InvalidBranchNaming => formatter.write_str(BRANCH_NAMING_INVALID),
            Self::InvalidAcceptedAdrImmutable => formatter.write_str(ACCEPTED_ADR_INVALID),
            Self::InvalidComplexityLimit => formatter.write_str(COMPLEXITY_AT_LEAST_ONE),
            Self::UnusedSuppressionDefeated => formatter.write_str(UNUSED_SUPPRESSION_ALWAYS_ON),
            Self::InvalidTodoMarkers => formatter.write_str(TODO_MARKERS_REQUIRED),
            Self::InvalidTodoReferencePrefixes => formatter.write_str(TODO_PREFIXES_REQUIRED),
            Self::InvalidBindingName => formatter.write_str(INVALID_BINDING),
            Self::InvalidRestrictedCallName => formatter.write_str(CALL_NAME_REQUIRED),
            Self::InvalidRestrictedImportName => formatter.write_str(IMPORT_NAME_REQUIRED),
            Self::InvalidLayerName => formatter.write_str(LAYER_NAME_REQUIRED),
            Self::InvalidPackageName => formatter.write_str(PACKAGE_NAME_REQUIRED),
            Self::InvalidForbiddenFilename => formatter.write_str(INVALID_FILENAME),
            Self::EmptyNamingScope { case } => write!(
                formatter,
                "architecture/filename-case scope for {case} {SCOPE_NAMES_NOTHING}"
            ),
            Self::DuplicatePackageName { name } => {
                duplicate(formatter, "security/forbidden-dependency", name)
            }
            Self::EmptyLayer { rule, name } => {
                write!(formatter, "{rule} {name} {LAYER_NEEDS_BOTH}")
            }
            Self::DuplicateLayerName { rule, name } => {
                write!(formatter, "{rule} lists {name} {LAYER_POSITION}")
            }
            Self::DuplicateRestrictedImportName { name } => {
                duplicate(formatter, "architecture/restricted-import", name)
            }
        }
    }
}

fn unknown_suite(formatter: &mut fmt::Formatter<'_>, name: &str) -> fmt::Result {
    write!(
        formatter,
        "unknown suite {name}; available suites are {}",
        suites::names().collect::<Vec<_>>().join(", ")
    )
}

fn duplicate(formatter: &mut fmt::Formatter<'_>, rule: &str, name: &str) -> fmt::Result {
    write!(
        formatter,
        "{rule} lists {name} more than once; one entry decides its allow-in boundary"
    )
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
            Self::UnsupportedVersion { .. }
            | Self::UnusedSuppressionDefeated
            | Self::InvalidComplexityLimit
            | Self::InvalidTodoMarkers
            | Self::InvalidTodoReferencePrefixes
            | Self::UnknownSuite { .. }
            | Self::InvalidBindingName
            | Self::InvalidRestrictedCallName
            | Self::DuplicateRestrictedCallName { .. }
            | Self::InvalidRestrictedImportName
            | Self::DuplicateRestrictedImportName { .. }
            | Self::InvalidLayerName
            | Self::InvalidPackageName
            | Self::InvalidForbiddenFilename
            | Self::EmptyNamingScope { .. }
            | Self::DuplicatePackageName { .. }
            | Self::EmptyLayer { .. }
            | Self::DuplicateLayerName { .. }
            | Self::BlankAllowIn { .. }
            | Self::InvalidExclude { .. } => None,
            Self::InvalidBranchNaming | Self::InvalidAcceptedAdrImmutable => None,
        }
    }
}
