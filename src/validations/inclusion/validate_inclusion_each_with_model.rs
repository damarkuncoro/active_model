use super::validate_inclusion_each::validate_inclusion_each;
use crate::errors::Errors;

/// Resolves allowed values from the model and checks every submitted item.
pub fn validate_inclusion_each_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    values: &[T],
    allowed: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let allowed = allowed(model);
    validate_inclusion_each(attribute, values, &allowed, errors, custom_message);
}
