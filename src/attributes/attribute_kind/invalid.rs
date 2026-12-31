use super::AttributeKind;
use crate::attributes::AttributeError;
use serde_json::Value;

pub(super) fn invalid(attribute: &str, expected: AttributeKind, value: Value) -> AttributeError {
    AttributeError::InvalidValue {
        attribute: attribute.to_owned(),
        expected,
        value,
    }
}
