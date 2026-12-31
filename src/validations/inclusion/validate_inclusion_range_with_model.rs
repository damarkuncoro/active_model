use super::validate_inclusion_range::validate_inclusion_range;
use crate::errors::Errors;
use std::ops::RangeBounds;

/// Resolves a range from the model and validates inclusion.
pub fn validate_inclusion_range_with_model<M, T, R, F>(
    attribute: &str,
    model: &M,
    value: &T,
    range: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialOrd + std::fmt::Debug,
    R: RangeBounds<T>,
    F: FnOnce(&M) -> R,
{
    validate_inclusion_range(attribute, value, &range(model), errors, custom_message);
}
