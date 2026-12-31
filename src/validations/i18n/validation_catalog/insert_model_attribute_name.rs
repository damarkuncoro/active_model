use super::ValidationCatalog;

impl ValidationCatalog {
    /// Registers an attribute translation scoped to one model key.
    pub fn insert_model_attribute_name(
        &mut self,
        locale: impl Into<String>,
        model_key: impl Into<String>,
        attribute: impl Into<String>,
        translated_name: impl Into<String>,
    ) {
        self.model_attributes.insert(
            (locale.into(), model_key.into(), attribute.into()),
            translated_name.into(),
        );
    }
}
