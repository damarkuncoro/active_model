use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    /// Returns all current raw inputs before registered type casting.
    pub fn attributes_before_type_cast(&self) -> &HashMap<String, Value> {
        &self.before_type_cast
    }
}
