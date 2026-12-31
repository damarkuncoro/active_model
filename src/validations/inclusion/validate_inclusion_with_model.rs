use super::validate_inclusion::validate_inclusion;
use crate::errors::Errors;

/// Resolves the accepted values from the model for each validation run.
pub fn validate_inclusion_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    value: &T,
    allowed: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let allowed = allowed(model);
    validate_inclusion(attribute, value, &allowed, errors, custom_message);
}
