use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeType};
use serde_json::Value;

impl AttributeSet {
    /// Registers an attribute that uses a previously registered custom type.
    pub fn register_custom(
        &mut self,
        key: impl Into<String>,
        type_name: impl Into<String>,
        default: Option<Value>,
    ) -> Result<(), AttributeError> {
        self.register_definition(key.into(), AttributeType::Custom(type_name.into()), default)
    }
}
