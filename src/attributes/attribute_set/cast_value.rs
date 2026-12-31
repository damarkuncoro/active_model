use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeType};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn cast_value(
        &self,
        key: &str,
        attribute_type: &AttributeType,
        value: Value,
    ) -> Result<Value, AttributeError> {
        match attribute_type {
            AttributeType::BuiltIn(kind) => kind.cast(key, value),
            AttributeType::Custom(type_name) => self.type_registry.cast(type_name, key, value),
        }
    }
}
