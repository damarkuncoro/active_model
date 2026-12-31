use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn on(mut self, context: impl Into<String>) -> Self {
        self.contexts.push(context.into());
        self
    }
}
