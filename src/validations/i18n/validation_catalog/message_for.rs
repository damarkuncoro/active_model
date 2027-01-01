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
        let locales = self.fallback_locales(locale);
        if let Some(model_key) = model_key {
            for locale in &locales {
                if let Some(message) = self.attribute_messages.get(&(
                    locale.clone(),
                    model_key.to_owned(),
                    attribute.to_owned(),
                    kind.to_owned(),
                )) {
                    return Some(message);
                }
            }
            for locale in &locales {
                if let Some(message) = self.model_messages.get(&(
                    locale.clone(),
                    model_key.to_owned(),
                    kind.to_owned(),
                )) {
                    return Some(message);
                }
            }
        }
        for locale in &locales {
            if let Some(message) = self.messages.get(&(locale.clone(), kind.to_owned())) {
                return Some(message);
            }
        }
        None
    }
}
