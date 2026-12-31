use super::ValidationRule;
use crate::validations::ValidationOptions;

impl<T> ValidationRule<T> {
    pub fn options(&self) -> &ValidationOptions {
        &self.options
    }
}
