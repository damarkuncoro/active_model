use super::ValidationRule;

impl<T> ValidationRule<T> {
    /// Skips the rule for one or more validation contexts.
    pub fn except_on<I, S>(mut self, contexts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.except_contexts
            .extend(contexts.into_iter().map(Into::into));
        self
    }
}
