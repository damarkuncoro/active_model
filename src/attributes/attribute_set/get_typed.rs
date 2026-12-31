use super::AttributeSet;
use crate::attributes::AttributeValue;

impl AttributeSet {
    /// Returns the native Rust representation for a registered attribute.
    pub fn get_typed(&self, key: &str) -> Option<&AttributeValue> {
        self.typed_attributes.get(key)
    }
}
