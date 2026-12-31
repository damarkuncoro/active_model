use super::AttributeDefinition;

impl AttributeDefinition {
    pub fn is_required(&self) -> bool {
        self.required
    }
}
