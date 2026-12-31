use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    pub fn previous_changes(&self) -> &HashMap<String, (Value, Value)> {
        &self.previous_changes
    }
}
