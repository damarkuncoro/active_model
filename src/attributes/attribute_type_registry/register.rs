use super::{AttributeTypeRegistry, CastFunction};
use serde_json::Value;
use std::sync::Arc;

impl AttributeTypeRegistry {
    /// Registers or replaces a custom type caster.
    pub fn register<F>(&mut self, name: impl Into<String>, cast: F)
    where
        F: Fn(Value) -> Result<Value, String> + Send + Sync + 'static,
    {
        self.types
            .insert(name.into(), Arc::new(cast) as CastFunction);
    }
}
