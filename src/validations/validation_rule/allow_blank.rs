use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn allow_blank(mut self, allow: bool) -> Self {
        self.options.allow_blank = allow;
        self
    }
}
