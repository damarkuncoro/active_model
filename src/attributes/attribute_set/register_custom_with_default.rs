use super::AttributeSet;
use crate::attributes::AttributeError;
use serde_json::Value;

impl AttributeSet {
    /// Registers a custom attribute with a default factory evaluated per set.
    pub fn register_custom_with_default<F>(
        &mut self,
        key: impl Into<String>,
        type_name: impl Into<String>,
        default: F,
    ) -> Result<(), AttributeError>
    where
        F: FnOnce() -> Value,
    {
        self.register_custom(key, type_name, Some(default()))
    }
}
