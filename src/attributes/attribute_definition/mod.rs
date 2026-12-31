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

mod attribute_type;
mod default_value;
mod is_nullable;
mod is_required;
mod kind;
mod new;
