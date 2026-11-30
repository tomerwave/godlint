use serde::Deserialize;

use crate::config::{Scoped, Severity};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountableSuppressionRule {
    pub severity: Severity,
    #[serde(default, rename = "only-in")]
    pub only_in: Vec<String>,
    #[serde(default, rename = "allow-in")]
    pub allow_in: Vec<String>,
    #[serde(default, rename = "require-owner")]
    pub require_owner: bool,
    #[serde(default, rename = "require-expiry")]
    pub require_expiry: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoLintSuppressionRule {
    pub severity: Severity,
    #[serde(default, rename = "only-in")]
    pub only_in: Vec<String>,
    #[serde(default, rename = "allow-in")]
    pub allow_in: Vec<String>,
    #[serde(default, rename = "include-godlint")]
    pub include_godlint: bool,
}

impl Scoped for AccountableSuppressionRule {
    fn only_in(&self) -> &[String] {
        &self.only_in
    }

    fn allow_in(&self) -> &[String] {
        &self.allow_in
    }
}

impl Scoped for NoLintSuppressionRule {
    fn only_in(&self) -> &[String] {
        &self.only_in
    }

    fn allow_in(&self) -> &[String] {
        &self.allow_in
    }
}
