use super::ValidationCatalog;

impl ValidationCatalog {
    /// Registers a validation template scoped to one model and error kind.
    pub fn insert_model_message(
        &mut self,
        locale: impl Into<String>,
        model_key: impl Into<String>,
        kind: impl Into<String>,
        template: impl Into<String>,
    ) {
        self.model_messages.insert(
            (locale.into(), model_key.into(), kind.into()),
            template.into(),
        );
    }
}
