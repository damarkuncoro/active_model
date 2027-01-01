use super::{AttributeSet, MissingAttributeError};
use serde_json::Value;

impl AttributeSet {
    /// Reads an attribute or returns a typed error when it is absent.
    pub fn require_attribute(
        &self,
        attribute: &str,
        model: &str,
    ) -> Result<&Value, MissingAttributeError> {
        self.get(attribute)
            .ok_or_else(|| MissingAttributeError::new(attribute, model))
    }
}
