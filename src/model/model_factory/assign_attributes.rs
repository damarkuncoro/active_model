use super::ModelFactory;
use serde_json::{Map, Value};

impl<M> ModelFactory<M> {
    /// Adds or replaces several default attributes used by every factory build.
    pub fn assign_attributes(mut self, attributes: &Map<String, Value>) -> Self {
        self.attributes.extend(
            attributes
                .iter()
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        self
    }
}
