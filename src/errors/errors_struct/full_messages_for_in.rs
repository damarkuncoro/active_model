use super::Errors;
use crate::validations::ValidationCatalog;

impl Errors {
    /// Returns translated full messages for one attribute.
    pub fn full_messages_for_in(
        &self,
        attribute: &str,
        locale: &str,
        catalog: &ValidationCatalog,
    ) -> Vec<String> {
        self.errors
            .iter()
            .filter(|error| error.attribute == attribute)
            .map(|error| {
                catalog
                    .attribute_name(locale, &error.attribute)
                    .map(|name| error.full_message_with_attribute(name))
                    .unwrap_or_else(|| error.full_message())
            })
            .collect()
    }
}
