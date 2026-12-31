use super::AttributeDefinition;
use crate::attributes::AttributeType;

impl AttributeDefinition {
    pub fn attribute_type(&self) -> &AttributeType {
        &self.attribute_type
    }
}
