use super::ValidationRule;
use std::sync::Arc;

impl<T> ValidationRule<T> {
    pub fn when<F>(mut self, condition: F) -> Self
    where
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        self.conditions.push(Arc::new(condition));
        self
    }
}
