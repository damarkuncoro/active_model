/// Optional virtual value submitted for a confirmation field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfirmationAttribute(Option<String>);

/// Model contract for retrieving virtual `*_confirmation` values.
pub trait ConfirmationAccess {
    fn confirmation_value(&self, attribute: &str) -> Option<&str>;
}

mod assign;
mod humanize_attribute;
mod new;
mod validate_confirmation;
mod validate_model_confirmation;
mod validate_string_confirmation;
mod value;

pub use validate_confirmation::validate_confirmation;
pub use validate_model_confirmation::validate_model_confirmation;
pub use validate_string_confirmation::validate_string_confirmation;
