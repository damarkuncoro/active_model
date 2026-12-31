use crate::errors::Errors;

pub fn validate_exclusion<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    value: &T,
    forbidden: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if forbidden.contains(value) {
        let msg = custom_message.unwrap_or("is reserved");
        errors.add(attribute, "exclusion", msg);
    }
}
