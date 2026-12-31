use super::default_accepted_values::default_accepted_values;
use super::validate_acceptance::validate_acceptance;
use super::ToAcceptanceValue;
use crate::errors::Errors;

/// Validates a checkbox using Rails' default accepted values (`true` and `"1"`).
pub fn validate_checkbox_acceptance<T: ToAcceptanceValue + ?Sized>(
    attribute: &str,
    value: Option<&T>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let accepted = default_accepted_values();
    validate_acceptance(attribute, value, &accepted, true, errors, custom_message);
}
