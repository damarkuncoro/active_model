use super::ValidationCatalog;

impl ValidationCatalog {
    /// Resolves a model-scoped name, then a locale-wide name, then a humanized fallback.
    pub fn human_attribute_name_for_model(
        &self,
        locale: &str,
        model_key: &str,
        attribute: &str,
    ) -> String {
        self.model_attribute_name(locale, model_key, attribute)
            .or_else(|| self.attribute_name(locale, attribute))
            .map(str::to_owned)
            .unwrap_or_else(|| self.human_attribute_name(locale, attribute))
    }
}
