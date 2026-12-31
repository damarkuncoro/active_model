use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeOrigin};
use serde_json::Value;

impl AttributeSet {
    /// Reapplies the registered normalizer to the current attribute value.
    pub fn normalize_attribute(&mut self, key: &str) -> Result<(), AttributeError> {
        let attribute_type = self
            .definitions
            .get(key)
            .ok_or_else(|| AttributeError::UnknownAttribute {
                attribute: key.to_owned(),
            })?
            .attribute_type()
            .clone();
        let value = self.attributes.get(key).cloned().unwrap_or(Value::Null);
        let normalized = self.cast_and_normalize(key, &attribute_type, value)?;
        let origin = self.origin_for(key).unwrap_or(AttributeOrigin::Default);
        self.set_current_value(key, &attribute_type, normalized, origin);
        Ok(())
    }
}
