use super::ActiveModelBuilder;
use serde_json::Value;

impl<M> ActiveModelBuilder<M> {
    /// Adds or replaces one named attribute in the model being built.
    pub fn set_attribute(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.attributes.insert(name.into(), value.into());
        self
    }
}
