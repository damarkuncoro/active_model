use super::AttributeDefinition;
use crate::attributes::AttributeType;
use serde_json::Value;

impl AttributeDefinition {
    pub(crate) fn new(attribute_type: AttributeType, default: Option<Value>) -> Self {
        Self {
            attribute_type,
            default: default.unwrap_or(Value::Null),
            required: false,
            nullable: true,
        }
    }
}
