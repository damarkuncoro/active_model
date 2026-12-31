use super::AttributeSet;

impl AttributeSet {
    /// Clears current change tracking for each named attribute.
    pub fn clear_attribute_changes(&mut self, attributes: &[&str]) {
        attributes
            .iter()
            .for_each(|attribute| self.clear_attribute_change(attribute));
    }
}
