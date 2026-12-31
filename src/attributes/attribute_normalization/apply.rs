use super::AttributeNormalization;
use serde_json::Value;

impl AttributeNormalization {
    pub(crate) fn apply(&self, value: &Value) -> Option<Value> {
        if value.is_null() && !self.apply_to_nil {
            None
        } else {
            Some((self.normalize)(value))
        }
    }
}
