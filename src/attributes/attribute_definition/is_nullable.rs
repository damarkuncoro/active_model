use super::AttributeDefinition;

impl AttributeDefinition {
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }
}
