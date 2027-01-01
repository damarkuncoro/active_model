use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn model_name(&self, locale: &str, model_key: &str) -> Option<&str> {
        self.fallback_locales(locale).iter().find_map(|locale| {
            self.model_names
                .get(&(locale.clone(), model_key.to_owned()))
                .map(String::as_str)
        })
    }
}
