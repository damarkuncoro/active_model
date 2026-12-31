use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct AttributeSet {
    attributes: HashMap<String, Value>,
}

impl AttributeSet {
    pub fn new() -> Self {
        Self {
            attributes: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: impl Into<String>, val: Value) {
        self.attributes.insert(key.into(), val);
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.attributes.get(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.attributes.remove(key)
    }

    pub fn inner(&self) -> &HashMap<String, Value> {
        &self.attributes
    }
}
