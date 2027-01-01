use crate::attributes::attribute_normalization::AttributeNormalization;
use crate::attributes::{
    AttributeDefinition, AttributeOrigin, AttributeTypeRegistry, AttributeValue,
};
use serde_json::Value;
use std::collections::HashMap;

/// Named JSON attributes with optional casting, normalization, and dirty tracking.
#[derive(Clone, Default)]
pub struct AttributeSet {
    attributes: HashMap<String, Value>,
    original_attributes: HashMap<String, Value>,
    before_type_cast: HashMap<String, Value>,
    original_before_type_cast: HashMap<String, Value>,
    typed_attributes: HashMap<String, AttributeValue>,
    original_typed_attributes: HashMap<String, AttributeValue>,
    origins: HashMap<String, AttributeOrigin>,
    original_origins: HashMap<String, AttributeOrigin>,
    previous_changes: HashMap<String, (Value, Value)>,
    definitions: HashMap<String, AttributeDefinition>,
    normalizers: HashMap<String, AttributeNormalization>,
    type_registry: AttributeTypeRegistry,
}

mod assign;
mod assign_attributes;
mod attribute_before_type_cast;
mod attribute_change;
mod attribute_changed;
mod attribute_changed_from_to;
mod attribute_names;
mod attribute_previous_change;
mod attribute_previously_changed;
mod attribute_previously_was;
mod attribute_was;
mod attributes;
mod attributes_before_type_cast;
mod cast_and_normalize;
mod cast_value;
mod changed_values;
mod changes;
mod clear_attribute_change;
mod clear_attribute_changes;
mod debug;
mod dirty;
mod get;
mod get_typed;
mod has_attribute;
mod has_user_provided_default;
mod inherit_schema;
mod inner;
mod mark_default_origin;
mod new;
mod normalize_all;
mod normalize_attribute;
mod normalize_with;
mod origin_for;
mod previous_changes;
mod register;
mod register_custom;
mod register_custom_with_default;
mod register_custom_with_user_default;
mod register_definition;
mod register_required;
mod register_type;
mod register_with_default;
mod register_with_user_default;
mod remove;
mod restore_attribute;
mod save_definition;
mod set;
mod set_current_value;
mod type_for_attribute;
mod type_name_for_attribute;
mod typed_value;
mod validate_schema;
mod was_user_provided;
