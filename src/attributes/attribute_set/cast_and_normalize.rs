use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeType};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn cast_and_normalize(
        &self,
        key: &str,
        attribute_type: &AttributeType,
        value: Value,
    ) -> Result<Value, AttributeError> {
        let cast = self.cast_value(key, attribute_type, value)?;
        let Some(normalizer) = self.normalizers.get(key) else {
            return Ok(cast);
        };
        let Some(normalized) = normalizer.apply(&cast) else {
            return Ok(cast);
        };
        self.cast_value(key, attribute_type, normalized)
    }
}
