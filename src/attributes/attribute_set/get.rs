use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.attributes.get(key)
    }
}
