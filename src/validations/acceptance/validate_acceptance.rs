use super::{AcceptanceValue, ToAcceptanceValue};
use crate::errors::Errors;

/// Validates that a present value matches one of the accepted values.
///
/// Pass `value: None` with `allow_nil: true` to match Rails' default
/// acceptance behavior, where an absent virtual checkbox is skipped.
pub fn validate_acceptance<T: ToAcceptanceValue + ?Sized>(
    attribute: &str,
    value: Option<&T>,
    accepted: &[AcceptanceValue],
    allow_nil: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let Some(value) = value else {
        if allow_nil {
            return;
        }
        errors.add(
            attribute,
            "accepted",
            custom_message.unwrap_or("must be accepted"),
        );
        return;
    };

    if !accepted.contains(&value.to_acceptance_value()) {
        errors.add(
            attribute,
            "accepted",
            custom_message.unwrap_or("must be accepted"),
        );
    }
}
