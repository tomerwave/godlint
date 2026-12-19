use serde::Deserialize;

use crate::config::{Scoped, Severity};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedNamesRule {
    pub severity: Severity,
    #[serde(default, rename = "only-in")]
    pub only_in: Vec<String>,
    #[serde(default, rename = "allow-in")]
    pub allow_in: Vec<String>,
    #[serde(default)]
    pub names: Vec<String>,
}

pub use ScopedNamesRule as RestrictedBindingNameRule;
pub use ScopedNamesRule as ForbiddenFilenameRule;
pub use ScopedNamesRule as NoEnvironmentLiteralRule;

impl Scoped for ScopedNamesRule {
    fn only_in(&self) -> &[String] {
        &self.only_in
    }

    fn allow_in(&self) -> &[String] {
        &self.allow_in
    }
}
