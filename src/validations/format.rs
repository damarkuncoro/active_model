use crate::errors::Errors;
use regex::Regex;

pub fn validate_format(
    attribute: &str,
    value: &str,
    pattern: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if let Ok(re) = Regex::new(pattern) {
        if !re.is_match(value) {
            let msg = custom_message.unwrap_or("is invalid");
            errors.add(attribute, "invalid", msg);
        }
    }
}
