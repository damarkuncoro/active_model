use super::AttributeSet;
use crate::dirty::Dirty;

impl Dirty for AttributeSet {
    fn is_changed(&self) -> bool {
        self.attributes
            .keys()
            .chain(self.original_attributes.keys())
            .any(|key| self.attributes.get(key) != self.original_attributes.get(key))
    }

    fn changed_attributes(&self) -> Vec<String> {
        let mut keys = self
            .attributes
            .keys()
            .chain(self.original_attributes.keys())
            .filter(|key| self.attributes.get(*key) != self.original_attributes.get(*key))
            .cloned()
            .collect::<Vec<_>>();
        keys.sort();
        keys.dedup();
        keys
    }

    fn was_changed(&self, attribute: &str) -> bool {
        self.attributes.get(attribute) != self.original_attributes.get(attribute)
    }

    fn changes_applied(&mut self) {
        self.previous_changes = self.changes();
        self.original_attributes = self.attributes.clone();
        self.original_before_type_cast = self.before_type_cast.clone();
        self.original_typed_attributes = self.typed_attributes.clone();
        self.original_origins = self.origins.clone();
    }

    fn clear_changes_information(&mut self) {
        self.original_attributes = self.attributes.clone();
        self.original_before_type_cast = self.before_type_cast.clone();
        self.original_typed_attributes = self.typed_attributes.clone();
        self.original_origins = self.origins.clone();
        self.previous_changes.clear();
    }

    fn restore_attributes(&mut self) {
        self.attributes = self.original_attributes.clone();
        self.before_type_cast = self.original_before_type_cast.clone();
        self.typed_attributes = self.original_typed_attributes.clone();
        self.origins = self.original_origins.clone();
    }
}
