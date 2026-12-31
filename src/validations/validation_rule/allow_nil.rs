use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn allow_nil(mut self, allow: bool) -> Self {
        self.options.allow_nil = allow;
        self
    }
}
