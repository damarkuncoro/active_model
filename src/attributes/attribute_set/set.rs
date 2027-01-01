use super::AttributeSet;
use crate::attributes::{AttributeOrigin, AttributeValue};
use serde_json::Value;

impl AttributeSet {
    /// Writes a JSON value directly without applying a registered type caster.
    pub fn set(&mut self, key: impl Into<String>, value: Value) {
        let key = key.into();
        self.original_attributes
            .entry(key.clone())
            .or_insert_with(|| value.clone());
        self.original_typed_attributes
            .entry(key.clone())
            .or_insert_with(|| AttributeValue::Json(value.clone()));
        self.original_origins
            .entry(key.clone())
            .or_insert(AttributeOrigin::DirectSet);
        self.attributes.insert(key.clone(), value.clone());
        self.before_type_cast
            .insert(key.clone(), value.clone());
        self.original_before_type_cast
            .entry(key.clone())
            .or_insert_with(|| value.clone());
        self.typed_attributes
            .insert(key.clone(), AttributeValue::Json(value));
        self.origins.insert(key, AttributeOrigin::DirectSet);
    }
}
