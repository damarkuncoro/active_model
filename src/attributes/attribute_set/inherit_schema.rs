use super::AttributeSet;
use crate::attributes::{AttributeError, AttributeOrigin};

impl AttributeSet {
    /// Inherits missing type definitions and normalizers from a parent schema.
    pub fn inherit_schema(&mut self, parent: &AttributeSet) -> Result<(), AttributeError> {
        self.type_registry.inherit(&parent.type_registry);
        let definitions = parent
            .definitions
            .iter()
            .map(|(key, definition)| (key.clone(), definition.clone()))
            .collect::<Vec<_>>();
        for (key, definition) in definitions {
            if self.definitions.contains_key(&key) {
                continue;
            }
            if let Some(normalizer) = parent.normalizers.get(&key) {
                self.normalizers.insert(key.clone(), normalizer.clone());
            }
            let attribute_type = definition.attribute_type().clone();
            let value =
                self.cast_and_normalize(&key, &attribute_type, definition.default_value().clone())?;
            self.save_definition(key, attribute_type, value, AttributeOrigin::Default);
        }
        Ok(())
    }
}
