use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn attribute_name(&self, locale: &str, attribute: &str) -> Option<&str> {
        self.fallback_locales(locale).iter().find_map(|locale| {
            self.attributes
                .get(&(locale.clone(), attribute.to_owned()))
                .map(String::as_str)
        })
    }
}
