use super::{
    validate_with_options::validate_length_with_options, DynamicLengthOptions, HasLength,
    LengthOptions,
};
use crate::errors::Errors;

/// Resolves dynamic length bounds from the model and applies the usual checks.
pub fn validate_length_with_model<M, T: HasLength>(
    attribute: &str,
    model: &M,
    value: &T,
    options: &DynamicLengthOptions<M>,
    errors: &mut Errors,
) {
    let resolved = LengthOptions {
        minimum: options.minimum.as_ref().map(|target| target(model)),
        maximum: options.maximum.as_ref().map(|target| target(model)),
        exact: options.exact.as_ref().map(|target| target(model)),
        in_range: options.in_range.as_ref().map(|target| target(model)),
        exclusive_range: options.exclusive_range.as_ref().map(|target| target(model)),
        too_short: options.too_short.clone(),
        too_long: options.too_long.clone(),
        wrong_length: options.wrong_length.clone(),
        allow_nil: options.allow_nil,
        allow_blank: options.allow_blank,
    };
    validate_length_with_options(attribute, value, &resolved, errors);
}
