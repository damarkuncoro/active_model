//! Attribute storage helpers.

mod assign_attributes_with_handler;
mod attribute_access;
mod attribute_access_trait;
mod attribute_definition;
mod attribute_error;
mod attribute_kind;
mod attribute_methods;
mod attribute_normalization;
mod attribute_origin;
mod attribute_parameters;
mod attribute_set;
mod attribute_type;
mod attribute_type_registry;
mod attribute_value;
mod decimal_value;
mod missing_attribute_error;
mod range_error;
mod require_attribute;

pub use assign_attributes_with_handler::assign_attributes_with_handler;
pub use attribute_access::{SliceAttributes, ValuesAt};
pub use attribute_access_trait::AttributeAccess;
pub use attribute_definition::AttributeDefinition;
pub use attribute_error::AttributeError;
pub use attribute_kind::AttributeKind;
pub use attribute_methods::AttributeMethods;
pub use attribute_origin::AttributeOrigin;
pub use attribute_parameters::{assign_parameters, AttributeAssignmentError, AttributeParameters};
pub use attribute_set::AttributeSet;
pub use attribute_type::AttributeType;
pub use attribute_type_registry::AttributeTypeRegistry;
pub use attribute_value::AttributeValue;
pub use decimal_value::DecimalValue;
pub use missing_attribute_error::MissingAttributeError;
pub use range_error::RangeError;
