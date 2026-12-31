use crate::errors::Errors;

/// Requires every submitted value to appear in the allowed set.
pub fn validate_inclusion_each<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    values: &[T],
    allowed: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if values.iter().any(|value| !allowed.contains(value)) {
        errors.add(
            attribute,
            "inclusion",
            custom_message.unwrap_or("is not included in the list"),
        );
    }
}
