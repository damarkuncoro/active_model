use super::{
    validate_with_options::validate_numericality_with_options, DynamicNumericalityOptions,
    NumericalValue, NumericalityOptions,
};
use crate::errors::Errors;
use std::fmt::Display;

/// Resolves numeric bounds against a model and runs the standard numericality checks.
pub fn validate_numericality_with_model<T, N>(
    attribute: &str,
    model: &T,
    value: N,
    options: &DynamicNumericalityOptions<T, N>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    N: NumericalValue + PartialOrd + Display,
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
    let in_range = options.in_range.as_ref().map(|target| target(model));
    let exclusive_range = options.exclusive_range.as_ref().map(|target| target(model));
    validate_numericality_with_options(
        attribute,
        value,
        NumericalityOptions {
            greater_than: gt,
            greater_than_or_equal_to: gte,
            equal_to: eq,
            less_than: lt,
            less_than_or_equal_to: lte,
            other_than: other,
            in_range,
            exclusive_range,
            only_integer: options.only_integer
                || options
                    .dynamic_only_integer
                    .as_ref()
                    .is_some_and(|condition| condition(model)),
            odd: options.odd,
            even: options.even,
            ..Default::default()
        },
        errors,
        custom_message,
    );
}
