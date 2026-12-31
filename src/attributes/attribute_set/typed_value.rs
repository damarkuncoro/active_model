use super::AttributeSet;
use crate::attributes::{AttributeType, AttributeValue};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn typed_value(
        &self,
        attribute_type: &AttributeType,
        value: &Value,
    ) -> AttributeValue {
        match attribute_type {
            AttributeType::BuiltIn(kind) => AttributeValue::from_cast_value(*kind, value)
                .unwrap_or_else(|| AttributeValue::Json(value.clone())),
            AttributeType::Custom(_) => AttributeValue::Json(value.clone()),
        }
    }
}
