use super::ValidationCatalog;

impl ValidationCatalog {
    /// Resolves a translated model name with the model's human name as fallback.
    pub fn human_model_name(&self, locale: &str, model_key: &str, fallback: &str) -> String {
        self.model_name(locale, model_key)
            .unwrap_or(fallback)
            .to_owned()
    }
}
