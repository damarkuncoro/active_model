use super::AttributeSet;
use crate::attributes::AttributeError;

impl AttributeSet {
    /// Captures the current value as the original before a direct mutation.
    pub fn attribute_will_change(&mut self, attribute: &str) -> Result<(), AttributeError> {
        if !self.definitions.contains_key(attribute) {
            return Err(AttributeError::UnknownAttribute {
                attribute: attribute.to_owned(),
            });
        }

        if self.attributes.get(attribute) == self.original_attributes.get(attribute) {
            let current = self
                .attributes
                .get(attribute)
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            self.original_attributes
                .insert(attribute.to_owned(), current);
        }

        Ok(())
    }
}
