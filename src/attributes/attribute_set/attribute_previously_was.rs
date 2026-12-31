use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn attribute_previously_was(&self, attribute: &str) -> Option<&Value> {
        self.attribute_previous_change(attribute)
            .map(|(original, _)| original)
    }
}
