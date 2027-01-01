use crate::attributes::{AttributeAccess, AttributeError};
use serde_json::Value;

/// Static attribute operations that can be used by model method macros.
pub trait AttributeMethods: AttributeAccess {
    fn has_attribute(&self, name: &str) -> bool {
        self.attribute_set().has_attribute(name)
    }

    fn attribute_present(&self, name: &str) -> bool {
        self.read_attribute(name).is_some_and(value_is_present)
    }

    fn clear_attribute(&mut self, name: &str) -> Result<(), AttributeError> {
        self.write_attribute(name, Value::Null)
    }
}

impl<T: AttributeAccess> AttributeMethods for T {}

fn value_is_present(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::String(value) => !value.trim().is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
        Value::Number(_) => true,
    }
}
