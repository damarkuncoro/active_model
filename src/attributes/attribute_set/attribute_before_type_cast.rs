use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    /// Returns the original assigned input before the registered caster ran.
    pub fn attribute_before_type_cast(&self, attribute: &str) -> Option<&Value> {
        self.before_type_cast.get(attribute)
    }
}
