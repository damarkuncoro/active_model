use super::AttributeSet;
use crate::attributes::AttributeError;

impl AttributeSet {
    /// Checks all stored values against the registered attribute definitions.
    pub fn validate_schema(&self) -> Result<(), Vec<AttributeError>> {
        let mut errors = Vec::new();
        for (key, value) in &self.attributes {
            let Some(definition) = self.definitions.get(key) else {
                errors.push(AttributeError::UnregisteredAttribute {
                    attribute: key.clone(),
                });
                continue;
            };
            if let Err(error) = self.cast_value(key, definition.attribute_type(), value.clone()) {
                errors.push(error);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
