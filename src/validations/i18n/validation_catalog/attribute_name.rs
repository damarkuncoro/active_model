use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn attribute_name(&self, locale: &str, attribute: &str) -> Option<&str> {
        self.attributes
            .get(&(locale.to_owned(), attribute.to_owned()))
            .map(String::as_str)
    }
}
