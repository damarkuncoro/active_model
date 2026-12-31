use super::ValidationRule;

impl<T> ValidationRule<T> {
    /// Supplies a custom `%{name}` interpolation value for the rule message.
    pub fn interpolate(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.options
            .interpolations
            .insert(name.into(), value.to_string());
        self
    }
}
