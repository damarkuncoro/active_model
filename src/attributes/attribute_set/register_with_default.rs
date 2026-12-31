use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeKind};
use serde_json::Value;

impl AttributeSet {
    /// Registers an attribute with a default factory evaluated for this set.
    pub fn register_with_default<F>(
        &mut self,
        key: impl Into<String>,
        kind: AttributeKind,
        default: F,
    ) -> Result<(), AttributeError>
    where
        F: FnOnce() -> Value,
    {
        self.register(key, kind, Some(default()))
    }
}
