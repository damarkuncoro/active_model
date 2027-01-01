use crate::attributes::{AttributeKind, RangeError};
use serde_json::Value;
use std::fmt;

/// Failure returned when a registered attribute cannot be assigned a value.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeError {
    UnregisteredAttribute {
        attribute: String,
    },
    RequiredAttributeMissing {
        attribute: String,
    },
    NullNotAllowed {
        attribute: String,
    },
    UnknownAttribute {
        attribute: String,
    },
    UnknownType {
        type_name: String,
    },
    CustomCast {
        attribute: String,
        type_name: String,
        message: String,
    },
    InvalidValue {
        attribute: String,
        expected: AttributeKind,
        value: Value,
    },
    OutOfRange(RangeError),
    InvalidIntegerLimit {
        attribute: String,
        limit_bytes: u8,
    },
}

impl fmt::Display for AttributeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnregisteredAttribute { attribute } => {
                write!(
                    formatter,
                    "attribute `{attribute}` is not in the registered schema"
                )
            }
            Self::RequiredAttributeMissing { attribute } => {
                write!(formatter, "required attribute `{attribute}` is missing")
            }
            Self::NullNotAllowed { attribute } => {
                write!(formatter, "attribute `{attribute}` cannot be null")
            }
            Self::UnknownAttribute { attribute } => {
                write!(formatter, "attribute `{attribute}` is not registered")
            }
            Self::UnknownType { type_name } => {
                write!(formatter, "attribute type `{type_name}` is not registered")
            }
            Self::CustomCast {
                attribute,
                type_name,
                message,
            } => write!(
                formatter,
                "cannot cast attribute `{attribute}` as `{type_name}`: {message}"
            ),
            Self::InvalidValue {
                attribute,
                expected,
                value,
            } => write!(
                formatter,
                "cannot cast {value} to {expected} for attribute `{attribute}`"
            ),
            Self::OutOfRange(error) => write!(formatter, "{error}"),
            Self::InvalidIntegerLimit { attribute, limit_bytes } => write!(
                formatter,
                "integer limit for attribute `{attribute}` must be between 1 and 8 bytes, got {limit_bytes}"
            ),
        }
    }
}

impl std::error::Error for AttributeError {}
