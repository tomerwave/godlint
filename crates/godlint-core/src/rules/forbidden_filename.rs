use crate::{
    analyzers::SourceFacts,
    config::{Config, ForbiddenFilenameRule, Severity},
    rules::{FileRule, Finding, Rule, Violation, evaluate_file_rule, module_path, when_configured},
    source::SourceFile,
};

pub struct ForbiddenFilename;

impl Rule for ForbiddenFilename {
    const ID: &'static str = "architecture/forbidden-filename";

    type Configuration = ForbiddenFilenameRule;

    fn severity(configuration: &Self::Configuration) -> Severity {
        configuration.severity
    }
}

impl FileRule for ForbiddenFilename {
    fn check(source: &SourceFile, configuration: &Self::Configuration) -> Option<Violation> {
        let name = module_path::last_segment(source.path_text(), '/');

        configuration
            .names
            .iter()
            .find(|candidate| *candidate == name)
            .map(|name| Violation::ForbiddenFilename { name: name.clone() })
    }
}

pub fn evaluate(facts: &[SourceFacts], config: &Config) -> Vec<Finding> {
    when_configured(config.rules.forbidden_filename.as_ref(), |rule| {
        evaluate_file_rule::<ForbiddenFilename>(facts, rule)
    })
}
