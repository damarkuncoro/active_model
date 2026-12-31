use super::ValidationCatalog;

impl ValidationCatalog {
    /// Registers a validation template scoped to one model attribute and kind.
    pub fn insert_attribute_message(
        &mut self,
        locale: impl Into<String>,
        model_key: impl Into<String>,
        attribute: impl Into<String>,
        kind: impl Into<String>,
        template: impl Into<String>,
    ) {
        self.attribute_messages.insert(
            (
                locale.into(),
                model_key.into(),
                attribute.into(),
                kind.into(),
            ),
            template.into(),
        );
    }
}
