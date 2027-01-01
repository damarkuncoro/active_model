use super::ActiveModelBuilder;
use serde_json::{Map, Value};

impl<M> ActiveModelBuilder<M> {
    /// Adds or replaces several named attributes in the model being built.
    pub fn assign_attributes(mut self, attributes: &Map<String, Value>) -> Self {
        self.attributes.extend(
            attributes
                .iter()
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        self
    }
}
