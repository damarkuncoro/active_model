use super::AttributeSet;

impl AttributeSet {
    /// Moves one current value into the baseline, clearing its unsaved change.
    pub fn clear_attribute_change(&mut self, attribute: &str) {
        if let Some(value) = self.attributes.get(attribute).cloned() {
            self.original_attributes.insert(attribute.to_owned(), value);
        } else {
            self.original_attributes.remove(attribute);
        }
        if let Some(value) = self.typed_attributes.get(attribute).cloned() {
            self.original_typed_attributes
                .insert(attribute.to_owned(), value);
        } else {
            self.original_typed_attributes.remove(attribute);
        }
        if let Some(origin) = self.origins.get(attribute).copied() {
            self.original_origins.insert(attribute.to_owned(), origin);
        } else {
            self.original_origins.remove(attribute);
        }
        if let Some(value) = self.before_type_cast.get(attribute).cloned() {
            self.original_before_type_cast
                .insert(attribute.to_owned(), value);
        } else {
            self.original_before_type_cast.remove(attribute);
        }
    }
}
