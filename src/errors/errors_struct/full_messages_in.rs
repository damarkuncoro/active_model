use super::Errors;
use crate::validations::ValidationCatalog;

impl Errors {
    /// Returns full messages using translated attribute names from a locale catalog.
    pub fn full_messages_in(&self, locale: &str, catalog: &ValidationCatalog) -> Vec<String> {
        self.errors
            .iter()
            .map(|error| {
                catalog
                    .attribute_name(locale, &error.attribute)
                    .map(|name| error.full_message_with_attribute(name))
                    .unwrap_or_else(|| error.full_message())
            })
            .collect()
    }
}
