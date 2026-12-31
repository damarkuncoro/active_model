use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    pub fn inner(&self) -> &HashMap<String, Value> {
        &self.attributes
    }
}
