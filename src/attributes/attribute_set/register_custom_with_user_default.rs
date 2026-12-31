use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeOrigin};
use serde_json::Value;

impl AttributeSet {
    /// Registers a custom type with a factory default supplied by the application.
    pub fn register_custom_with_user_default<F>(
        &mut self,
        key: impl Into<String>,
        type_name: impl Into<String>,
        default: F,
    ) -> Result<(), AttributeError>
    where
        F: FnOnce() -> Value,
    {
        let key = key.into();
        self.register_custom_with_default(key.clone(), type_name, default)?;
        self.mark_default_origin(&key, AttributeOrigin::UserProvidedDefault);
        Ok(())
    }
}
