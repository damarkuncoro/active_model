use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeKind, AttributeOrigin};
use serde_json::Value;

impl AttributeSet {
    /// Registers a factory default and marks its origin as application-provided.
    pub fn register_with_user_default<F>(
        &mut self,
        key: impl Into<String>,
        kind: AttributeKind,
        default: F,
    ) -> Result<(), AttributeError>
    where
        F: FnOnce() -> Value,
    {
        let key = key.into();
        self.register_with_default(key.clone(), kind, default)?;
        self.origins
            .insert(key.clone(), AttributeOrigin::UserProvidedDefault);
        self.original_origins
            .insert(key, AttributeOrigin::UserProvidedDefault);
        Ok(())
    }
}
