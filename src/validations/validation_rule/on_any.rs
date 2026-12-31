use super::ValidationRule;

impl<T> ValidationRule<T> {
    /// Runs the rule in any one of the listed contexts.
    pub fn on_any<I, S>(mut self, contexts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.contexts.extend(contexts.into_iter().map(Into::into));
        self
    }
}
