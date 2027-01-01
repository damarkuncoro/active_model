use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn model_name(&self, locale: &str, model_key: &str) -> Option<&str> {
        self.model_names
            .get(&(locale.to_owned(), model_key.to_owned()))
            .map(String::as_str)
    }
}
