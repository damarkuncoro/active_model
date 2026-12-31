use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn insert_attribute_name(
        &mut self,
        locale: impl Into<String>,
        attribute: impl Into<String>,
        translated_name: impl Into<String>,
    ) {
        self.attributes
            .insert((locale.into(), attribute.into()), translated_name.into());
    }
}
