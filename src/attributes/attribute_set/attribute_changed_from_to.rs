use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    /// Checks whether the current unsaved change exactly matches a value pair.
    pub fn attribute_changed_from_to(&self, attribute: &str, from: &Value, to: &Value) -> bool {
        self.attribute_change(attribute)
            .is_some_and(|(old, new)| old == *from && new == *to)
    }
}
