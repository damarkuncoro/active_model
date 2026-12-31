use super::ValidationRule;
use std::sync::Arc;

impl<T> ValidationRule<T> {
    pub fn unless<F>(mut self, condition: F) -> Self
    where
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        self.unless_conditions.push(Arc::new(condition));
        self
    }
}
