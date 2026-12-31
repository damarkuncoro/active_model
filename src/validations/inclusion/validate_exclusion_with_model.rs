use super::validate_exclusion::validate_exclusion;
use crate::errors::Errors;

/// Resolves forbidden values from the model for each validation run.
pub fn validate_exclusion_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    value: &T,
    forbidden: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let forbidden = forbidden(model);
    validate_exclusion(attribute, value, &forbidden, errors, custom_message);
}
