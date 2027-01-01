use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.typed_attributes.remove(key);
        self.origins.remove(key);
        self.before_type_cast.remove(key);
        self.attributes.remove(key)
    }
}
