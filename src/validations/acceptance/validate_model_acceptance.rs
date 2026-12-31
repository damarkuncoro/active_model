use super::default_accepted_values::default_accepted_values;
use super::{VirtualAcceptanceAccess, VirtualAcceptanceAttribute};
use crate::errors::Errors;

/// Validates a virtual acceptance field exposed through `VirtualAcceptanceAccess`.
pub fn validate_model_acceptance<T: VirtualAcceptanceAccess + ?Sized>(
    model: &T,
    attribute: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let accepted = default_accepted_values();
    let value = model
        .acceptance_attribute(attribute)
        .and_then(VirtualAcceptanceAttribute::value);
    if !value.is_some_and(|value| accepted.contains(value)) {
        errors.add(
            attribute,
            "accepted",
            custom_message.unwrap_or("must be accepted"),
        );
    }
}
