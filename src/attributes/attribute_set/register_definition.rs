use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeOrigin, AttributeType};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn register_definition(
        &mut self,
        key: String,
        attribute_type: AttributeType,
        default: Option<Value>,
    ) -> Result<(), AttributeError> {
        let initial = self
            .attributes
            .get(&key)
            .cloned()
            .or(default)
            .unwrap_or(Value::Null);
        let value = self.cast_and_normalize(&key, &attribute_type, initial)?;
        self.save_definition(key, attribute_type, value, AttributeOrigin::Default);
        Ok(())
    }
}
