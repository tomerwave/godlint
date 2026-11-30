use serde::Deserialize;

use crate::config::{Scoped, Severity};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedAdrImmutableRule {
    pub severity: Severity,
    #[serde(default, rename = "only-in")]
    pub only_in: Vec<String>,
    #[serde(default, rename = "allow-in")]
    pub allow_in: Vec<String>,
    #[serde(default = "default_adr_directory")]
    pub directory: String,
    #[serde(default = "default_accepted_statuses")]
    pub accepted: Vec<String>,
    #[serde(default = "default_superseded_statuses")]
    pub superseded: Vec<String>,
}

impl AcceptedAdrImmutableRule {
    pub fn at(severity: Severity) -> Self {
        Self {
            severity,
            only_in: Vec::new(),
            allow_in: Vec::new(),
            directory: default_adr_directory(),
            accepted: default_accepted_statuses(),
            superseded: default_superseded_statuses(),
        }
    }
}

impl Scoped for AcceptedAdrImmutableRule {
    fn only_in(&self) -> &[String] {
        &self.only_in
    }

    fn allow_in(&self) -> &[String] {
        &self.allow_in
    }
}

pub(crate) fn default_adr_directory() -> String {
    "docs/adr".into()
}

pub(crate) fn default_accepted_statuses() -> Vec<String> {
    vec!["Accepted".into()]
}

pub(crate) fn default_superseded_statuses() -> Vec<String> {
    vec!["Superseded by".into()]
}
