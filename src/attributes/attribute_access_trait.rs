use crate::attributes::{AttributeError, AttributeSet, MissingAttributeError};
use serde_json::Value;
use std::collections::HashMap;

/// Name-based access contract for models that own an `AttributeSet`.
pub trait AttributeAccess {
    fn attribute_set(&self) -> &AttributeSet;
    fn attribute_set_mut(&mut self) -> &mut AttributeSet;

    fn attributes(&self) -> &HashMap<String, Value> {
        self.attribute_set().attributes()
    }

    fn attribute_names(&self) -> Vec<String> {
        self.attribute_set().attribute_names()
    }

    fn read_attribute(&self, name: &str) -> Option<&Value> {
        self.attribute_set().get(name)
    }

    fn read_required_attribute(&self, name: &str) -> Result<&Value, MissingAttributeError> {
        self.attribute_set()
            .require_attribute(name, std::any::type_name::<Self>())
    }

    fn write_attribute(&mut self, name: &str, value: Value) -> Result<(), AttributeError> {
        self.attribute_set_mut().assign(name, value)
    }

    fn assign_attributes(
        &mut self,
        values: &serde_json::Map<String, Value>,
    ) -> Result<(), AttributeError> {
        self.attribute_set_mut().assign_attributes(values)
    }

    fn normalize_registered_attributes(&mut self) -> Result<(), Vec<AttributeError>> {
        self.attribute_set_mut().normalize_all()
    }
}
