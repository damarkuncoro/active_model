use super::AttributeSet;

impl AttributeSet {
    /// Returns the registered built-in or custom type name.
    pub fn type_name_for_attribute(&self, key: &str) -> Option<&str> {
        self.definitions
            .get(key)
            .map(|definition| definition.attribute_type().name())
    }
}
