use super::ValidationCatalog;

impl ValidationCatalog {
    /// Registers a translated human name for one model and locale.
    pub fn insert_model_name(
        &mut self,
        locale: impl Into<String>,
        model_key: impl Into<String>,
        translated_name: impl Into<String>,
    ) {
        self.model_names
            .insert((locale.into(), model_key.into()), translated_name.into());
    }
}
