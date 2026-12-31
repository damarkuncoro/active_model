use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn attribute_previous_change(&self, attribute: &str) -> Option<&(Value, Value)> {
        self.previous_changes.get(attribute)
    }
}
