use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeOrigin};
use serde_json::Value;

impl AttributeSet {
    /// Casts and assigns a value using the attribute's registered type.
    pub fn assign(&mut self, key: &str, value: Value) -> Result<(), AttributeError> {
        let before_type_cast = value.clone();
        let attribute_type = self
            .definitions
            .get(key)
            .ok_or_else(|| AttributeError::UnknownAttribute {
                attribute: key.to_owned(),
            })?
            .attribute_type()
            .clone();
        let cast = self.cast_and_normalize(key, &attribute_type, value)?;
        self.set_current_value(key, &attribute_type, cast, AttributeOrigin::UserAssigned);
        self.before_type_cast
            .insert(key.to_owned(), before_type_cast);
        Ok(())
    }
}
