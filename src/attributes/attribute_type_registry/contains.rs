use super::AttributeTypeRegistry;

impl AttributeTypeRegistry {
    pub fn contains(&self, name: &str) -> bool {
        self.types.contains_key(name)
    }
}
