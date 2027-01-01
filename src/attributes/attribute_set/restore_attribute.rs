use super::AttributeSet;

impl AttributeSet {
    /// Restores one attribute from its current baseline.
    pub fn restore_attribute(&mut self, attribute: &str) {
        match self.original_attributes.get(attribute).cloned() {
            Some(value) => {
                self.attributes.insert(attribute.to_owned(), value);
            }
            None => {
                self.attributes.remove(attribute);
            }
        }
        match self.original_typed_attributes.get(attribute).cloned() {
            Some(value) => {
                self.typed_attributes.insert(attribute.to_owned(), value);
            }
            None => {
                self.typed_attributes.remove(attribute);
            }
        }
        match self.original_before_type_cast.get(attribute).cloned() {
            Some(value) => {
                self.before_type_cast.insert(attribute.to_owned(), value);
            }
            None => {
                self.before_type_cast.remove(attribute);
            }
        }
        match self.original_origins.get(attribute).copied() {
            Some(origin) => {
                self.origins.insert(attribute.to_owned(), origin);
            }
            None => {
                self.origins.remove(attribute);
            }
        }
    }
}
