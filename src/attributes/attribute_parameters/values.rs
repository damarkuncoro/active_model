use super::AttributeParameters;
use serde_json::{Map, Value};

impl AttributeParameters {
    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }
}
