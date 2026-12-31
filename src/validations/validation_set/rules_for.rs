use super::ValidationSet;
use crate::validations::ValidationRule;

impl<T> ValidationSet<T> {
    /// Returns all rules registered for one attribute, preserving declaration order.
    pub fn rules_for(&self, attribute: &str) -> Vec<&ValidationRule<T>> {
        self.rules
            .iter()
            .filter(|rule| rule.attribute() == attribute)
            .collect()
    }
}
