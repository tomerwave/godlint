use crate::{
    date::Date,
    rules::{Finding, Reporting, Rule, Violation, report},
    suppression::Suppression,
};

pub trait SuppressionRule: Rule {
    fn check(
        suppression: &Suppression,
        configuration: &Self::Configuration,
        today: Date,
    ) -> Vec<Violation>;
}

pub fn evaluate_suppression_rule<R: SuppressionRule>(
    suppressions: &[Suppression],
    configuration: &R::Configuration,
    today: Date,
) -> Vec<Finding> {
    report(
        Reporting::of::<R>(configuration),
        suppressions.iter().flat_map(move |suppression| {
            R::check(suppression, configuration, today)
                .into_iter()
                .map(move |violation| {
                    (
                        suppression.source().text_file(),
                        suppression.range(),
                        violation,
                    )
                })
        }),
    )
}
