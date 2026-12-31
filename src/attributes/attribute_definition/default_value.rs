use super::AttributeDefinition;
use serde_json::Value;

impl AttributeDefinition {
    pub fn default_value(&self) -> &Value {
        &self.default
    }
}
