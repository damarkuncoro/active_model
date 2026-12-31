use super::validate_exclusion_any::validate_exclusion_any;
use crate::errors::Errors;

/// Resolves forbidden values from the model and checks every submitted item.
pub fn validate_exclusion_any_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    values: &[T],
    forbidden: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let forbidden = forbidden(model);
    validate_exclusion_any(attribute, values, &forbidden, errors, custom_message);
}
