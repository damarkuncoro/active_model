use super::ValidationCatalog;

impl ValidationCatalog {
    /// Looks up attribute, model, then locale-wide validation messages.
    pub fn message_for(
        &self,
        locale: &str,
        model_key: Option<&str>,
        attribute: &str,
        kind: &str,
    ) -> Option<&str> {
        if let Some(model_key) = model_key {
            if let Some(message) = self.attribute_messages.get(&(
                locale.to_owned(),
                model_key.to_owned(),
                attribute.to_owned(),
                kind.to_owned(),
            )) {
                return Some(message);
            }
            if let Some(message) = self.model_messages.get(&(
                locale.to_owned(),
                model_key.to_owned(),
                kind.to_owned(),
            )) {
                return Some(message);
            }
        }
        self.message(locale, kind)
    }
}
