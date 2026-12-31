use crate::errors::Errors;

/// Fails when any submitted value appears in the forbidden set.
pub fn validate_exclusion_any<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    values: &[T],
    forbidden: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if values.iter().any(|value| forbidden.contains(value)) {
        errors.add(
            attribute,
            "exclusion",
            custom_message.unwrap_or("is reserved"),
        );
    }
}
