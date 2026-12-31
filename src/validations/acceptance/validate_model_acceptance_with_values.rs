use super::validate_acceptance_values::validate_acceptance_values;
use super::{AcceptanceValue, VirtualAcceptanceAccess, VirtualAcceptanceAttribute};
use crate::errors::Errors;

/// Uses an accepted-value list computed from the current model state.
pub fn validate_model_acceptance_with_values<T, F>(
    model: &T,
    attribute: &str,
    accepted: F,
    allow_nil: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: VirtualAcceptanceAccess + ?Sized,
    F: FnOnce(&T) -> Vec<AcceptanceValue>,
{
    let accepted = accepted(model);
    let value = model
        .acceptance_attribute(attribute)
        .and_then(VirtualAcceptanceAttribute::value);
    validate_acceptance_values(
        attribute,
        value,
        &accepted,
        allow_nil,
        errors,
        custom_message,
    );
}
