use crate::errors::Errors;

/// Optional virtual value submitted for a confirmation field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfirmationAttribute(Option<String>);

impl ConfirmationAttribute {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn value(&self) -> Option<&str> {
        self.0.as_deref()
    }
    pub fn assign(&mut self, value: Option<String>) {
        self.0 = value;
    }
}

/// Model contract for retrieving virtual `*_confirmation` values.
pub trait ConfirmationAccess {
    fn confirmation_value(&self, attribute: &str) -> Option<&str>;
}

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

/// Validates a string confirmation and attaches the error to the virtual field.
pub fn validate_string_confirmation(
    attribute: &str,
    value: &str,
    confirmation: Option<&str>,
    case_sensitive: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let Some(confirmation) = confirmation else {
        return;
    };
    let matches = if case_sensitive {
        value == confirmation
    } else {
        value.to_lowercase() == confirmation.to_lowercase()
    };
    if !matches {
        let message = custom_message
            .unwrap_or("doesn't match %{translated_attribute_name}")
            .replace("%{attribute}", attribute)
            .replace("%{value}", value)
            .replace(
                "%{translated_attribute_name}",
                &humanize_attribute(attribute),
            );
        errors.add(format!("{attribute}_confirmation"), "confirmation", message);
    }
}

fn humanize_attribute(attribute: &str) -> String {
    let normalized = attribute.replace('_', " ");
    let mut chars = normalized.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// Reads a virtual confirmation field through the model contract and validates it.
pub fn validate_model_confirmation<M: ConfirmationAccess + ?Sized>(
    model: &M,
    attribute: &str,
    value: &str,
    case_sensitive: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    validate_string_confirmation(
        attribute,
        value,
        model.confirmation_value(attribute),
        case_sensitive,
        errors,
        custom_message,
    );
}
