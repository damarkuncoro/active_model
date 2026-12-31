use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.options.message = Some(message.into());
        self
    }
}
