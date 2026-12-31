use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    /// Registers or replaces an application-defined type caster.
    pub fn register_type<F>(&mut self, type_name: impl Into<String>, cast: F)
    where
        F: Fn(Value) -> Result<Value, String> + Send + Sync + 'static,
    {
        self.type_registry.register(type_name, cast);
    }
}
