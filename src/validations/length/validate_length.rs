use super::HasLength;
use crate::errors::Errors;

pub fn validate_length<T: HasLength>(
    attribute: &str,
    value: &T,
    min: Option<usize>,
    max: Option<usize>,
    exact: Option<usize>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let len = value.length();

    if let Some(e) = exact {
        if len != e {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("is the wrong length (should be {} characters)", e));
            errors.add(attribute, "wrong_length", msg);
            return;
        }
    }

    if let Some(m) = min {
        if len < m {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("is too short (minimum is {} characters)", m));
            errors.add(attribute, "too_short", msg);
        }
    }

    if let Some(m) = max {
        if len > m {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("is too long (maximum is {} characters)", m));
            errors.add(attribute, "too_long", msg);
        }
    }
}
