use super::ValidationSet;
use crate::validations::ValidationRule;

impl<T> ValidationSet<T> {
    pub fn add(&mut self, rule: ValidationRule<T>) -> &mut Self {
        self.rules.push(rule);
        self
    }
}
