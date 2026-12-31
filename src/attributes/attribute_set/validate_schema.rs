use super::AttributeSet;
use crate::attributes::AttributeError;

impl AttributeSet {
    /// Checks all stored values against the registered attribute definitions.
    pub fn validate_schema(&self) -> Result<(), Vec<AttributeError>> {
        let mut errors = Vec::new();
        for (key, definition) in &self.definitions {
            let value = self
                .attributes
                .get(key)
                .unwrap_or(definition.default_value());
            if definition.is_required() && value.is_null() {
                errors.push(AttributeError::RequiredAttributeMissing {
                    attribute: key.clone(),
                });
            } else if !definition.is_nullable() && value.is_null() {
                errors.push(AttributeError::NullNotAllowed {
                    attribute: key.clone(),
                });
            }
        }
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
