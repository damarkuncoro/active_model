use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn count(mut self, count: impl ToString) -> Self {
        self.options.count = Some(count.to_string());
        self
    }
}
