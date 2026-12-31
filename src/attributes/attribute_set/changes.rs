use super::AttributeSet;
use serde_json::Value;
use std::collections::HashMap;

impl AttributeSet {
    /// Returns unsaved changes as `attribute -> (original, current)`.
    pub fn changes(&self) -> HashMap<String, (Value, Value)> {
        self.attributes
            .keys()
            .chain(self.original_attributes.keys())
            .filter_map(|key| {
                let original = self
                    .original_attributes
                    .get(key)
                    .cloned()
                    .unwrap_or(Value::Null);
                let current = self.attributes.get(key).cloned().unwrap_or(Value::Null);
                (original != current).then(|| (key.clone(), (original, current)))
            })
            .collect()
    }
}
