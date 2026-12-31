use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn attribute_change(&self, attribute: &str) -> Option<(Value, Value)> {
        self.changes().remove(attribute)
    }
}
