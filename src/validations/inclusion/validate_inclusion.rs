use crate::errors::Errors;

pub fn validate_inclusion<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    value: &T,
    allowed: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if !allowed.contains(value) {
        let msg = custom_message.unwrap_or("is not included in the list");
        errors.add(attribute, "inclusion", msg);
    }
}
