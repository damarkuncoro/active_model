use super::validate_format_pattern::validate_format_pattern;
use crate::errors::Errors;

pub fn validate_format(
    attribute: &str,
    value: &str,
    pattern: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    validate_format_pattern(attribute, value, pattern, true, errors, custom_message);
}
