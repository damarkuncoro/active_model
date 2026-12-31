use super::AttributeDefinition;

impl AttributeDefinition {
    pub fn kind(&self) -> Option<crate::attributes::AttributeKind> {
        self.attribute_type.kind()
    }
}
