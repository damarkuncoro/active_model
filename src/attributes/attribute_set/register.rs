use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeKind, AttributeType};
use serde_json::Value;

impl AttributeSet {
    /// Registers an attribute with a built-in type and optional default.
    pub fn register(
        &mut self,
        key: impl Into<String>,
        kind: AttributeKind,
        default: Option<Value>,
    ) -> Result<(), AttributeError> {
        self.register_definition(key.into(), AttributeType::BuiltIn(kind), default)
    }
}
