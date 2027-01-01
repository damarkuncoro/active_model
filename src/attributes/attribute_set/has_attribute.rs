use super::AttributeSet;

impl AttributeSet {
    /// Returns whether the attribute is declared in this set's schema.
    pub fn has_attribute(&self, key: &str) -> bool {
        self.definitions.contains_key(key)
    }
}
