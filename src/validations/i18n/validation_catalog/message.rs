use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn message(&self, locale: &str, kind: &str) -> Option<&str> {
        self.messages
            .get(&(locale.to_owned(), kind.to_owned()))
            .map(String::as_str)
    }
}
