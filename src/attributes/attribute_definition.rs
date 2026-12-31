use crate::attributes::AttributeType;
use serde_json::Value;

/// Type and default value declared for one attribute.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeDefinition {
    attribute_type: AttributeType,
    default: Value,
    pub(crate) required: bool,
    pub(crate) nullable: bool,
}

impl AttributeDefinition {
    pub(crate) fn new(attribute_type: AttributeType, default: Option<Value>) -> Self {
        Self {
            attribute_type,
            default: default.unwrap_or(Value::Null),
            required: false,
            nullable: true,
        }
    }

    pub fn kind(&self) -> Option<crate::attributes::AttributeKind> {
        self.attribute_type.kind()
    }

    pub fn attribute_type(&self) -> &AttributeType {
        &self.attribute_type
    }

    pub fn default_value(&self) -> &Value {
        &self.default
    }

    pub fn is_required(&self) -> bool {
        self.required
    }

    pub fn is_nullable(&self) -> bool {
        self.nullable
    }
}
