use crate::attributes::AttributeKind;

/// Identifies a built-in or application-defined attribute type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeType {
    BuiltIn(AttributeKind),
    Custom(String),
}

mod kind;
mod name;
