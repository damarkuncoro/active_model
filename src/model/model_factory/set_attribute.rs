use super::ModelFactory;
use serde_json::Value;

impl<M> ModelFactory<M> {
    /// Adds or replaces one default attribute used by every factory build.
    pub fn set_attribute(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.attributes.insert(name.into(), value.into());
        self
    }
}
