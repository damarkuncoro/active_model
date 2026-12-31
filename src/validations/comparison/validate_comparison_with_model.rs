use super::{
    validate_comparison::validate_comparison, ComparisonOptions, DynamicComparisonOptions,
};
use crate::errors::Errors;
use std::fmt::Display;

/// Resolves dynamic targets from the current model before checking comparisons.
pub fn validate_comparison_with_model<T, N>(
    attribute: &str,
    model: &T,
    value: &N,
    options: &DynamicComparisonOptions<T, N>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    N: PartialOrd + Display,
{
    let gt = options.greater_than.as_ref().map(|target| target(model));
    let gte = options
        .greater_than_or_equal_to
        .as_ref()
        .map(|target| target(model));
    let eq = options.equal_to.as_ref().map(|target| target(model));
    let lt = options.less_than.as_ref().map(|target| target(model));
    let lte = options
        .less_than_or_equal_to
        .as_ref()
        .map(|target| target(model));
    let other = options.other_than.as_ref().map(|target| target(model));
    validate_comparison(
        attribute,
        value,
        ComparisonOptions {
            greater_than: gt.as_ref(),
            greater_than_or_equal_to: gte.as_ref(),
            equal_to: eq.as_ref(),
            less_than: lt.as_ref(),
            less_than_or_equal_to: lte.as_ref(),
            other_than: other.as_ref(),
        },
        errors,
        custom_message,
    );
}
