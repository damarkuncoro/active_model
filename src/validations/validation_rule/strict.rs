use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn strict(mut self, strict: bool) -> Self {
        self.options.strict = strict;
        self
    }
}
