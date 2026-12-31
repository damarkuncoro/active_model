use super::humanize_attribute::humanize_attribute;
use crate::errors::Errors;

/// Validates a string confirmation and attaches the error to the virtual field.
pub fn validate_string_confirmation(
    attribute: &str,
    value: &str,
    confirmation: Option<&str>,
    case_sensitive: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let Some(confirmation) = confirmation else {
        return;
    };
    let matches = if case_sensitive {
        value == confirmation
    } else {
        value.to_lowercase() == confirmation.to_lowercase()
    };
    if !matches {
        let message = custom_message
            .unwrap_or("doesn't match %{translated_attribute_name}")
            .replace("%{attribute}", attribute)
            .replace("%{value}", value)
            .replace(
                "%{translated_attribute_name}",
                &humanize_attribute(attribute),
            );
        errors.add(format!("{attribute}_confirmation"), "confirmation", message);
    }
}
