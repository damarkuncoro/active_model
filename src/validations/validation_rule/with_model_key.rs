use super::ValidationRule;

impl<T> ValidationRule<T> {
    /// Selects model-scoped entries in a `ValidationCatalog`.
    pub fn with_model_key(mut self, model_key: impl Into<String>) -> Self {
        self.model_key = Some(model_key.into());
        self
    }
}
