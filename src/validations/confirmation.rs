use crate::errors::Errors;

pub fn validate_confirmation<T: PartialEq>(
    attribute: &str,
    value: &T,
    confirmation_value: &T,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if value != confirmation_value {
        let msg = custom_message.unwrap_or("doesn't match confirmation");
        errors.add(attribute, "confirmation", msg);
    }
}
