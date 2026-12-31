use super::AttributeSet;
use crate::attributes::attribute_normalization::AttributeNormalization;
use crate::attributes::AttributeError;
use serde_json::Value;

impl AttributeSet {
    /// Registers an idempotent normalization applied to future typed assignments.
    pub fn normalize_with<F>(
        &mut self,
        key: &str,
        apply_to_nil: bool,
        normalize: F,
    ) -> Result<(), AttributeError>
    where
        F: Fn(&Value) -> Value + Send + Sync + 'static,
    {
        if !self.definitions.contains_key(key) {
            return Err(AttributeError::UnknownAttribute {
                attribute: key.to_owned(),
            });
        }
        self.normalizers.insert(
            key.to_owned(),
            AttributeNormalization::new(apply_to_nil, normalize),
        );
        Ok(())
    }
}
