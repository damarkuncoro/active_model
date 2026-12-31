use super::validate_acceptance::validate_acceptance;
use super::AcceptanceValue;
use crate::errors::Errors;

/// Checks an already normalized virtual value against an explicit accepted list.
pub fn validate_acceptance_values(
    attribute: &str,
    value: Option<&AcceptanceValue>,
    accepted: &[AcceptanceValue],
    allow_nil: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    validate_acceptance(
        attribute,
        value,
        accepted,
        allow_nil,
        errors,
        custom_message,
    );
}
