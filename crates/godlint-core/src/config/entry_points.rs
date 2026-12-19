use serde::Deserialize;

use crate::config::{Scoped, Severity};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReexportsOnlyRule {
    pub severity: Severity,
    #[serde(default, rename = "only-in")]
    pub only_in: Vec<String>,
    #[serde(default, rename = "entry-points")]
    pub entry_points: Vec<String>,
    #[serde(default, rename = "allow-in")]
    pub allow_in: Vec<String>,
}

impl Scoped for ReexportsOnlyRule {
    fn only_in(&self) -> &[String] {
        &self.only_in
    }

    fn allow_in(&self) -> &[String] {
        &self.allow_in
    }
}
