use super::IsPresent;
use crate::errors::Errors;

pub fn validate_absence<T: IsPresent>(
    attribute: &str,
    value: &T,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if value.is_present() {
        let msg = custom_message.unwrap_or("must be blank");
        errors.add(attribute, "present", msg);
    }
}
