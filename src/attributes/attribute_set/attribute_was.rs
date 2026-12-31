use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn attribute_was(&self, attribute: &str) -> Option<&Value> {
        self.original_attributes.get(attribute)
    }
}
