use super::{validate_format::validate_format, validate_format_without::validate_format_without};
use crate::errors::Errors;

/// Resolves the regex from the model each time this format rule runs.
pub fn validate_format_with_model<M, F>(
    attribute: &str,
    model: &M,
    value: &str,
    pattern: F,
    without: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    F: FnOnce(&M) -> String,
{
    let pattern = pattern(model);
    if without {
        validate_format_without(attribute, value, &pattern, errors, custom_message);
    } else {
        validate_format(attribute, value, &pattern, errors, custom_message);
    }
}
