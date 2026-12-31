use super::IsPresent;
use crate::errors::Errors;

pub fn validate_presence<T: IsPresent>(
    attribute: &str,
    value: &T,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if !value.is_present() {
        let msg = custom_message.unwrap_or("can't be blank");
        errors.add(attribute, "blank", msg);
    }
}
