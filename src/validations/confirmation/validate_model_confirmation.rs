use super::validate_string_confirmation::validate_string_confirmation;
use super::ConfirmationAccess;
use crate::errors::Errors;

/// Reads a virtual confirmation field through the model contract and validates it.
pub fn validate_model_confirmation<M: ConfirmationAccess + ?Sized>(
    model: &M,
    attribute: &str,
    value: &str,
    case_sensitive: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    validate_string_confirmation(
        attribute,
        value,
        model.confirmation_value(attribute),
        case_sensitive,
        errors,
        custom_message,
    );
}
