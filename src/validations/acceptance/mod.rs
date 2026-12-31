/// Values supported by the default and custom acceptance checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcceptanceValue {
    Bool(bool),
    String(String),
    Integer(i64),
}

/// Storage for a virtual checkbox/acceptance attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VirtualAcceptanceAttribute(Option<AcceptanceValue>);

/// Model contract for named virtual acceptance attributes.
pub trait VirtualAcceptanceAccess {
    fn acceptance_attribute(&self, name: &str) -> Option<&VirtualAcceptanceAttribute>;
    fn acceptance_attribute_mut(&mut self, name: &str) -> Option<&mut VirtualAcceptanceAttribute>;
}

/// Converts a model field value into a comparable acceptance value.
pub trait ToAcceptanceValue {
    fn to_acceptance_value(&self) -> AcceptanceValue;
}

mod acceptance_value;
mod assign;
mod bool_value;
mod default_accepted_values;
mod integer_values;
mod is_accepted;
mod new;
mod str_value;
mod string_value;
mod validate_acceptance;
mod validate_acceptance_values;
mod validate_checkbox_acceptance;
mod validate_model_acceptance;
mod validate_model_acceptance_with_values;
mod value;

pub use validate_acceptance::validate_acceptance;
pub use validate_acceptance_values::validate_acceptance_values;
pub use validate_checkbox_acceptance::validate_checkbox_acceptance;
pub use validate_model_acceptance::validate_model_acceptance;
pub use validate_model_acceptance_with_values::validate_model_acceptance_with_values;
