use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    /// Returns all current attribute values by name.
    pub fn attributes(&self) -> &HashMap<String, Value> {
        self.inner()
    }
}
