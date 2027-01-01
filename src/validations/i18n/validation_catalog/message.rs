use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn message(&self, locale: &str, kind: &str) -> Option<&str> {
        self.fallback_locales(locale).iter().find_map(|locale| {
            self.messages
                .get(&(locale.clone(), kind.to_owned()))
                .map(String::as_str)
        })
    }
}
