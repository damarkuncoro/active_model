use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeKind};
use serde_json::Value;

impl AttributeSet {
    /// Registers an attribute that must have a non-null value when schema validation runs.
    pub fn register_required(
        &mut self,
        key: impl Into<String>,
        kind: AttributeKind,
        default: Option<Value>,
    ) -> Result<(), AttributeError> {
        let key = key.into();
        self.register(key.clone(), kind, default)?;
        if let Some(definition) = self.definitions.get_mut(&key) {
            definition.required = true;
            definition.nullable = false;
        }
        Ok(())
    }
}
