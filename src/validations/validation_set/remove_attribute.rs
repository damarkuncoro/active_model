use super::ValidationSet;
use crate::validations::ValidationRule;

impl<T> ValidationSet<T> {
    /// Removes and returns every rule for the named attribute.
    pub fn remove_attribute(&mut self, attribute: &str) -> Vec<ValidationRule<T>> {
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.rules.len());
        for rule in self.rules.drain(..) {
            if rule.attribute() == attribute {
                removed.push(rule);
            } else {
                kept.push(rule);
            }
        }
        self.rules = kept;
        removed
    }
}
