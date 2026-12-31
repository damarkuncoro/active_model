use super::validate_format_pattern::validate_format_pattern;
use crate::errors::Errors;

/// Validates that a string does not match a regular expression (`without`).
pub fn validate_format_without(
    attribute: &str,
    value: &str,
    pattern: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    validate_format_pattern(attribute, value, pattern, false, errors, custom_message);
}
