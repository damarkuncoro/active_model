use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    /// Returns original values for attributes with unsaved changes.
    pub fn changed_values(&self) -> HashMap<String, Value> {
        self.changes()
            .into_iter()
            .map(|(attribute, (original, _))| (attribute, original))
            .collect()
    }
}
